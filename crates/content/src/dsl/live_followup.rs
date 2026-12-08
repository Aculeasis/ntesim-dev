//! Read-only view of control flow up to the next possible player input.
use super::*;

// Branches with a shared suffix can expand more quickly than their source.
// A bounded preview leaves complex control to the ordinary interpreter.
const MAX_PREVIEW_NODES: usize = 128;
const MAX_EXPRESSION_STEPS: usize = 1024;

#[derive(Clone, Copy)]
pub(crate) struct FollowupAction<'a> {
    pub(crate) actor: &'a str,
    pub(crate) action: &'a ActionInvocation,
    pub(super) depth: usize,
}

impl<'a> FollowupAction<'a> {
    pub(crate) fn parameter_values(
        self,
        rotation: &Rotation<'a>,
        host: &impl ExpressionContext,
        include: impl Fn(&str) -> bool,
    ) -> Option<Vec<(&'a str, Value)>> {
        let mut evaluator = Evaluator::new(MAX_EXPRESSION_STEPS);
        let context = Context {
            scopes: &rotation.scopes[..self.depth],
            host,
        };
        self.action
            .params
            .iter()
            .filter(|(name, _)| include(name))
            .map(|(name, expr)| Some((name.as_str(), evaluator.evaluate(expr, &context).ok()?)))
            .collect()
    }
}

pub(crate) struct ConditionalFollowup<'a> {
    root: Branch<'a>,
    pub(crate) actions: Vec<FollowupAction<'a>>,
}

enum Branch<'a> {
    Completion,
    Action(usize),
    Decision {
        condition: &'a Expression,
        depth: usize,
        yes: Box<Self>,
        no: Box<Self>,
    },
}

impl<'a> ConditionalFollowup<'a> {
    pub(crate) fn selected_index(
        &self,
        rotation: &Rotation<'a>,
        host: &impl ExpressionContext,
    ) -> Option<usize> {
        let mut evaluator = Evaluator::new(MAX_EXPRESSION_STEPS);
        let mut branch = &self.root;
        loop {
            match branch {
                Branch::Completion => return None,
                Branch::Action(action) => return Some(*action),
                Branch::Decision {
                    condition,
                    depth,
                    yes,
                    no,
                } => {
                    let context = Context {
                        scopes: &rotation.scopes[..*depth],
                        host,
                    };
                    branch = if evaluator
                        .evaluate(condition, &context)
                        .ok()?
                        .truthy()
                        .ok()?
                    {
                        yes
                    } else {
                        no
                    };
                }
            }
        }
    }
}

impl<'a> Rotation<'a> {
    pub(crate) fn conditional_followup(&self) -> Option<ConditionalFollowup<'a>> {
        let mut preview = Preview {
            remaining: MAX_PREVIEW_NODES,
            actions: Vec::new(),
        };
        let root = preview.scan(Cursor::Frames(&self.frames, self.scopes.len()))?;
        matches!(root, Branch::Decision { .. }).then_some(ConditionalFollowup {
            root,
            actions: preview.actions,
        })
    }
}

#[derive(Clone, Copy)]
enum Cursor<'stack, 'a> {
    End,
    Frames(&'stack [Frame<'a>], usize),
    Statements(&'a [Statement], usize, &'stack Self),
}

struct Preview<'a> {
    remaining: usize,
    actions: Vec<FollowupAction<'a>>,
}

impl<'a> Preview<'a> {
    fn scan(&mut self, cursor: Cursor<'_, 'a>) -> Option<Branch<'a>> {
        self.remaining = self.remaining.checked_sub(1)?;
        match cursor {
            Cursor::End => Some(Branch::Completion),
            Cursor::Frames(frames, depth) => {
                let Some((frame, rest)) = frames.split_last() else {
                    return Some(Branch::Completion);
                };
                let tail = Cursor::Frames(rest, depth);
                match frame {
                    Frame::LeaveScope => self.scan(Cursor::Frames(rest, depth - 1)),
                    Frame::Action(actor, action, _) => Some(self.action(actor, action, depth)),
                    Frame::Actions(actor, actions) => match actions.first() {
                        Some(action) => Some(self.action(actor, action, depth)),
                        None => self.scan(tail),
                    },
                    Frame::Statements(body) => self.scan(Cursor::Statements(body, depth, &tail)),
                    Frame::Loop {
                        kind: Loop::While(condition, body),
                        ..
                    } if starts_with_input(body) => {
                        self.decision(condition, depth, body, &Cursor::End, tail)
                    }
                    Frame::Loop {
                        kind: Loop::Repeat(0, _),
                        ..
                    } => self.scan(tail),
                    Frame::Loop {
                        kind: Loop::Repeat(_, body),
                        ..
                    } => self.scan(Cursor::Statements(body, depth, &Cursor::End)),
                    Frame::Loop { .. } => Some(Branch::Completion),
                }
            }
            Cursor::Statements(body, depth, tail) => {
                let Some((statement, rest)) = body.split_first() else {
                    return self.scan(*tail);
                };
                let rest = Cursor::Statements(rest, depth, tail);
                if is_delay_statement(statement) {
                    return self.scan(rest);
                }
                match &statement.kind {
                    StatementKind::ActionList { actor, actions } => {
                        Some(self.action(actor, actions.first()?, depth))
                    }
                    StatementKind::If {
                        condition,
                        then_branch,
                        else_branch,
                    } if starts_with_input(then_branch)
                        || else_branch.as_deref().is_some_and(starts_with_input) =>
                    {
                        let otherwise =
                            Cursor::Statements(else_branch.as_deref().unwrap_or(&[]), depth, &rest);
                        self.decision(condition, depth, then_branch, &rest, otherwise)
                    }
                    StatementKind::While { condition, body } if starts_with_input(body) => {
                        self.decision(condition, depth, body, &Cursor::End, rest)
                    }
                    _ => Some(Branch::Completion),
                }
            }
        }
    }

    fn action(&mut self, actor: &'a str, action: &'a ActionInvocation, depth: usize) -> Branch<'a> {
        let candidate = FollowupAction {
            actor,
            action,
            depth,
        };
        let index = self
            .actions
            .iter()
            .position(|known| {
                std::ptr::eq(known.action, action) && known.depth == depth && known.actor == actor
            })
            .unwrap_or_else(|| {
                self.actions.push(candidate);
                self.actions.len() - 1
            });
        Branch::Action(index)
    }

    fn decision(
        &mut self,
        condition: &'a Expression,
        depth: usize,
        body: &'a [Statement],
        body_tail: &Cursor<'_, 'a>,
        otherwise: Cursor<'_, 'a>,
    ) -> Option<Branch<'a>> {
        Some(Branch::Decision {
            condition,
            depth,
            yes: Box::new(self.scan(Cursor::Statements(body, depth, body_tail))?),
            no: Box::new(self.scan(otherwise)?),
        })
    }
}

fn starts_with_input(body: &[Statement]) -> bool {
    let Some(statement) = body.first() else {
        return false;
    };
    match &statement.kind {
        StatementKind::ActionList { .. } => true,
        StatementKind::If {
            then_branch,
            else_branch,
            ..
        } => {
            starts_with_input(then_branch) || else_branch.as_deref().is_some_and(starts_with_input)
        }
        StatementKind::While { body, .. } => starts_with_input(body),
        _ => is_delay_statement(statement),
    }
}
