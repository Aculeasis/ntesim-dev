//! Read-only view of control flow up to the next possible player input.
use super::*;

// Branches with a shared suffix can expand more quickly than their source.
// A bounded preview leaves complex control to the ordinary interpreter.
const MAX_PREVIEW_NODES: usize = 128;
const MAX_EXPRESSION_STEPS: usize = 1024;

// Future range iterations have a new read-only binding, while the
// remaining enclosing scopes can be borrowed from the live rotation.
#[derive(Clone, PartialEq, Eq)]
pub(super) struct Scope<'a> {
    depth: usize,
    counters: Vec<(&'a str, i64)>,
}

impl Scope<'_> {
    pub(super) fn current(depth: usize) -> Self {
        Self {
            depth,
            counters: Vec::new(),
        }
    }
}

pub(crate) struct FollowupAction<'a> {
    pub(crate) actor: &'a str,
    pub(crate) action: &'a ActionInvocation,
    pub(super) scope: Scope<'a>,
}

impl<'a> FollowupAction<'a> {
    pub(crate) fn parameter_values(
        &self,
        rotation: &Rotation<'a>,
        host: &impl ExpressionContext,
        include: impl Fn(&str) -> bool,
    ) -> Option<Vec<(&'a str, Value)>> {
        let mut evaluator = Evaluator::new(MAX_EXPRESSION_STEPS);
        let context = Context {
            scopes: &rotation.scopes[..self.scope.depth],
            preview_counters: &self.scope.counters,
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
        scope: Scope<'a>,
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
                    scope,
                    yes,
                    no,
                } => {
                    let context = Context {
                        scopes: &rotation.scopes[..scope.depth],
                        preview_counters: &scope.counters,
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
            rotation: self,
            evaluator: Evaluator::new(MAX_EXPRESSION_STEPS),
            remaining: MAX_PREVIEW_NODES,
            actions: Vec::new(),
        };
        let root = preview.scan(Cursor::Frames(&self.frames, self.scopes.len()))?;
        (!matches!(root, Branch::Completion)).then_some(ConditionalFollowup {
            root,
            actions: preview.actions,
        })
    }
}

#[derive(Clone, Copy)]
enum Cursor<'stack, 'a> {
    End,
    Frames(&'stack [Frame<'a>], usize),
    Statements(&'a [Statement], &'stack Scope<'a>, &'stack Self),
    Range(
        &'a RangeForStatement,
        i64,
        i64,
        &'stack Scope<'a>,
        &'stack Self,
    ),
}

struct Preview<'r, 'a> {
    rotation: &'r Rotation<'a>,
    evaluator: Evaluator,
    remaining: usize,
    actions: Vec<FollowupAction<'a>>,
}

impl<'a> Preview<'_, 'a> {
    // Lexical expressions can be resolved once. Combat observations
    // must wait for a live input gate (or ordinary completion for bounds).
    fn lexical(&mut self, expr: &Expression, scope: &Scope<'a>) -> Option<Value> {
        let context = Context {
            scopes: &self.rotation.scopes[..scope.depth],
            preview_counters: &scope.counters,
            host: &evaluate::EmptyContext,
        };
        self.evaluator.evaluate(expr, &context).ok()
    }

    fn bound(&mut self, expr: &Expression, scope: &Scope<'a>) -> Option<i64> {
        self.lexical(expr, scope)?
            .number()
            .ok()?
            .to_signed_safe_integer()
            .ok()
    }

    fn scan(&mut self, cursor: Cursor<'_, 'a>) -> Option<Branch<'a>> {
        self.remaining = self.remaining.checked_sub(1)?;
        match cursor {
            Cursor::End => Some(Branch::Completion),
            Cursor::Frames(frames, depth) => {
                let Some((frame, rest)) = frames.split_last() else {
                    return Some(Branch::Completion);
                };
                let tail = Cursor::Frames(rest, depth);
                let scope = &Scope::current(depth);
                match frame {
                    Frame::LeaveScope => self.scan(Cursor::Frames(rest, depth - 1)),
                    Frame::Action(actor, action, _) => Some(self.action(actor, action, scope)),
                    Frame::Actions(actor, actions) => match actions.first() {
                        Some(action) => Some(self.action(actor, action, scope)),
                        None => self.scan(tail),
                    },
                    Frame::Statements(body) => self.scan(Cursor::Statements(body, scope, &tail)),
                    Frame::Loop {
                        kind: Loop::While(condition, body),
                        ..
                    } if starts_with_input(body) => {
                        self.decision(condition, scope, body, &Cursor::End, tail)
                    }
                    Frame::Loop {
                        kind: Loop::Repeat(0, _),
                        ..
                    } => self.scan(tail),
                    Frame::Loop {
                        kind: Loop::Repeat(_, body),
                        ..
                    } => {
                        // A pass that reaches the end without an input, wait or
                        // write sees the same state on every remaining pass.
                        // Preview it once, then follow the enclosing scope.
                        self.scan(Cursor::Statements(body, scope, &tail))
                    }
                    Frame::Loop {
                        kind: Loop::RangeFor(loop_, values),
                        ..
                    } => self.scan(Cursor::Range(loop_, values.start, values.end, scope, &tail)),
                    Frame::Loop { .. } => Some(Branch::Completion),
                }
            }
            Cursor::Range(loop_, next, end, outer, tail) => {
                if next >= end {
                    return self.scan(*tail);
                }
                let mut scope = outer.clone();
                scope.counters.push((&loop_.var_name, next));
                let rest = Cursor::Range(loop_, next + 1, end, outer, tail);
                self.scan(Cursor::Statements(&loop_.body, &scope, &rest))
            }
            Cursor::Statements(body, scope, tail) => {
                let Some((statement, rest)) = body.split_first() else {
                    return self.scan(*tail);
                };
                let rest = Cursor::Statements(rest, scope, tail);
                if is_delay_statement(statement) {
                    return self.scan(rest);
                }
                match &statement.kind {
                    StatementKind::ActionList { actor, actions } => {
                        Some(self.action(actor, actions.first()?, scope))
                    }
                    StatementKind::Repeat { count, body } => {
                        let Some(count) = self.bound(count, scope).filter(|count| *count >= 0)
                        else {
                            return Some(Branch::Completion);
                        };
                        if count == 0 {
                            self.scan(rest)
                        } else {
                            self.scan(Cursor::Statements(body, scope, &rest))
                        }
                    }
                    StatementKind::RangeFor(loop_) => {
                        let (Some(start), Some(end)) = (
                            self.bound(&loop_.start, scope),
                            self.bound(&loop_.end, scope),
                        ) else {
                            return Some(Branch::Completion);
                        };
                        let end = end + i64::from(loop_.inclusive);
                        self.scan(Cursor::Range(loop_, start, end, scope, &rest))
                    }
                    StatementKind::If {
                        condition,
                        then_branch,
                        else_branch,
                    } if starts_with_input(then_branch)
                        || else_branch.as_deref().is_some_and(starts_with_input) =>
                    {
                        let otherwise =
                            Cursor::Statements(else_branch.as_deref().unwrap_or(&[]), scope, &rest);
                        self.decision(condition, scope, then_branch, &rest, otherwise)
                    }
                    StatementKind::While { condition, body } if starts_with_input(body) => {
                        self.decision(condition, scope, body, &Cursor::End, rest)
                    }
                    _ => Some(Branch::Completion),
                }
            }
        }
    }

    fn action(
        &mut self,
        actor: &'a str,
        action: &'a ActionInvocation,
        scope: &Scope<'a>,
    ) -> Branch<'a> {
        let candidate = FollowupAction {
            actor,
            action,
            scope: scope.clone(),
        };
        let index = self
            .actions
            .iter()
            .position(|known| {
                std::ptr::eq(known.action, action) && known.scope == *scope && known.actor == actor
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
        scope: &Scope<'a>,
        body: &'a [Statement],
        body_tail: &Cursor<'_, 'a>,
        otherwise: Cursor<'_, 'a>,
    ) -> Option<Branch<'a>> {
        let then = Cursor::Statements(body, scope, body_tail);
        if let Some(selected) = self.lexical(condition, scope).and_then(|v| v.truthy().ok()) {
            return self.scan(if selected { then } else { otherwise });
        }

        // Exhausting the preview in one arm must not displace a simple
        // sibling input. Reserve its first statement and a possible suffix.
        let reserve = self.remaining.min(2);
        self.remaining -= reserve;
        let yes = self.scan(then).unwrap_or(Branch::Completion);
        self.remaining += reserve;
        let no = self.scan(otherwise).unwrap_or(Branch::Completion);
        Some(Branch::Decision {
            condition,
            scope: scope.clone(),
            yes: Box::new(yes),
            no: Box::new(no),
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
        StatementKind::While { body, .. } | StatementKind::Repeat { body, .. } => {
            starts_with_input(body)
        }
        StatementKind::RangeFor(loop_) => starts_with_input(&loop_.body),
        _ => is_delay_statement(statement),
    }
}
