//! Resumable, exact rotation control flow. The host owns combat and time.
//!
//! Each call runs only until the next authored input/wait. Resuming samples the
//! host again, without replaying earlier expressions or resetting lexical state.

use super::{
    evaluate::{Bindings, EvaluationError, Evaluator, ExpressionContext, Value},
    number::ExactNumber,
    *,
};
use std::collections::BTreeMap;

#[path = "live_followup.rs"]
mod followup;
pub(crate) use followup::{ConditionalFollowup, FollowupAction};

#[derive(Debug, PartialEq)]
pub enum Input<'a> {
    Set {
        destination: &'a SetDestination,
        value: Value,
    },
    Action {
        actor: &'a str,
        action: &'a str,
        params: Vec<(&'a str, Value)>,
    },
    Wait(Value),
    WaitUntil(Value),
    WaitForEnergy(Value),
    Delay(u64),
}

#[derive(Debug, PartialEq)]
pub struct Occurrence<'a> {
    /// Monotonic trial-local identity; repeated source ranges remain distinct.
    pub index: usize,
    pub loc: &'a SourceLocation,
    pub input: Input<'a>,
    origin: InputSource<'a>,
}

#[derive(Debug, PartialEq)]
enum InputSource<'a> {
    Statement(&'a Statement),
    Action(&'a ActionInvocation),
}

impl Occurrence<'_> {
    /// Keep the recorded input location intact. Only refine conversion failures,
    /// using the values already sampled by this occurrence.
    pub(crate) fn error_loc(&self) -> &SourceLocation {
        match (&self.input, &self.origin) {
            (Input::Action { action, params, .. }, InputSource::Action(site)) => {
                for (field, (key, value)) in site.params.iter().zip(params) {
                    if super::action_parameters::scalar_key(action, key)
                        && super::action_parameters::check_scalar(action, key, value).is_err()
                    {
                        return &field.value.range;
                    }
                }
            }
            (
                Input::Wait(value) | Input::WaitUntil(value) | Input::WaitForEnergy(value),
                InputSource::Statement(site),
            ) => {
                let converted = value.number().and_then(|n| {
                    if matches!(self.input, Input::WaitForEnergy(_)) {
                        n.to_safe_integer()
                    } else {
                        n.to_microseconds()
                    }
                });
                if converted.is_err()
                    && let StatementKind::Expression(Expression {
                        kind: ExpressionKind::Call { args, .. },
                        ..
                    }) = &site.kind
                {
                    return &args[0].range;
                }
            }
            _ => {}
        }
        self.loc
    }
}

struct Variable {
    value: Value,
    constant: bool,
}

// A lexical expression can short-circuit before reaching a combat observation.
#[derive(Default)]
struct FieldProbe(std::cell::Cell<bool>);

impl ExpressionContext for FieldProbe {
    fn identifier(&self, name: &str) -> Result<Value, String> {
        evaluate::EmptyContext.identifier(name)
    }

    fn field(&self, parts: &[String]) -> Result<Value, String> {
        self.0.set(true);
        evaluate::EmptyContext.field(parts)
    }
}

struct Context<'a, H> {
    scopes: &'a [BTreeMap<String, Variable>],
    host: &'a H,
    preview_counters: &'a [(&'a str, i64)],
}

impl<H: ExpressionContext> ExpressionContext for Context<'_, H> {
    fn identifier(&self, name: &str) -> Result<Value, String> {
        if let Some(&(_, value)) = self
            .preview_counters
            .iter()
            .rev()
            .find(|(key, _)| name == *key)
        {
            return Ok(Value::Number(ExactNumber::from(value)));
        }
        self.scopes
            .iter()
            .rev()
            .find_map(|scope| scope.get(name))
            .map(|variable| variable.value.clone())
            .ok_or_else(|| format!("Unknown variable '{name}'."))
    }

    fn field(&self, parts: &[String]) -> Result<Value, String> {
        self.host.field(parts)
    }
}

enum Loop<'a> {
    While(&'a Expression, &'a [Statement]),
    Repeat(u64, &'a [Statement]),
    For(&'a ForStatement, bool),
    RangeFor(&'a RangeForStatement, std::ops::Range<i64>),
}

enum Frame<'a> {
    Statements(&'a [Statement]),
    LeaveScope,
    Loop {
        kind: Loop<'a>,
        loc: &'a SourceLocation,
        exit_depth: usize,
    },
    Actions(&'a str, &'a [ActionInvocation]),
    Action(&'a str, &'a ActionInvocation, u64),
}

pub struct Rotation<'a> {
    frames: Vec<Frame<'a>>,
    scopes: Vec<BTreeMap<String, Variable>>,
    evaluator: Evaluator,
    max_inputs: usize,
    inputs: usize,
    pending_delay: Option<&'a SourceLocation>,
    buffered: Option<Result<Occurrence<'a>, EvaluationError>>,
}

impl<'a> Rotation<'a> {
    pub fn new(
        statements: &'a [Statement],
        constants: &Bindings,
        max_steps: usize,
        max_inputs: usize,
    ) -> Self {
        Self {
            frames: vec![Frame::Statements(statements)],
            scopes: vec![
                constants
                    .0
                    .iter()
                    .map(|(name, value)| {
                        (
                            name.clone(),
                            Variable {
                                value: value.clone(),
                                constant: true,
                            },
                        )
                    })
                    .collect(),
            ],
            evaluator: Evaluator::new(max_steps),
            max_inputs,
            inputs: 0,
            pending_delay: None,
            buffered: None,
        }
    }

    pub fn steps(&self) -> usize {
        self.evaluator.steps()
    }

    /// Inspect an adjacent action without evaluating its parameters or control flow.
    pub(crate) fn following_action(&self) -> Option<FollowupAction<'a>> {
        let mut depth = self.scopes.len();
        for frame in self.frames.iter().rev() {
            let statement = match frame {
                Frame::Action(actor, action, _) => {
                    return Some(FollowupAction {
                        actor,
                        action,
                        scope: followup::Scope::current(depth),
                    });
                }
                Frame::Actions(actor, actions) => {
                    if let Some(action) = actions.first() {
                        return Some(FollowupAction {
                            actor,
                            action,
                            scope: followup::Scope::current(depth),
                        });
                    }
                    continue;
                }
                Frame::Statements(statements) => {
                    statements.iter().find(|stmt| !is_delay_statement(stmt))
                }
                Frame::LeaveScope => {
                    depth -= 1;
                    continue;
                }
                Frame::Loop {
                    kind: Loop::Repeat(0, _),
                    ..
                } => continue,
                Frame::Loop {
                    kind: Loop::Repeat(_, body),
                    ..
                } => {
                    if body.is_empty() {
                        continue;
                    }
                    body.iter().find(|stmt| !is_delay_statement(stmt))
                }
                Frame::Loop { .. } => return None,
            };
            if let Some(statement) = statement {
                return match &statement.kind {
                    StatementKind::ActionList { actor, actions } => {
                        actions.first().map(|action| FollowupAction {
                            actor,
                            action,
                            scope: followup::Scope::current(depth),
                        })
                    }
                    _ => None,
                };
            }
        }
        None
    }

    fn eval(
        &mut self,
        expression: &Expression,
        host: &impl ExpressionContext,
    ) -> Result<Value, EvaluationError> {
        self.evaluator.evaluate(
            expression,
            &Context {
                scopes: &self.scopes,
                host,
                preview_counters: &[],
            },
        )
    }

    fn error(message: impl Into<String>, loc: &SourceLocation) -> EvaluationError {
        EvaluationError {
            code: validation::DiagnosticCode::Evaluation,
            message: message.into(),
            loc: loc.clone(),
        }
    }

    fn declare(
        &mut self,
        name: &str,
        value: Value,
        constant: bool,
        loc: &SourceLocation,
    ) -> Result<(), EvaluationError> {
        value
            .number()
            .map_err(|message| Self::error(message, loc))?;
        let scope = self.scopes.last_mut().expect("root scope");
        if scope.contains_key(name) {
            return Err(Self::error(format!("Duplicate variable '{name}'."), loc));
        }
        scope.insert(name.into(), Variable { value, constant });
        Ok(())
    }

    fn assign(
        &mut self,
        name: &str,
        value: Value,
        loc: &SourceLocation,
    ) -> Result<(), EvaluationError> {
        value
            .number()
            .map_err(|message| Self::error(message, loc))?;
        let variable = self
            .scopes
            .iter_mut()
            .rev()
            .find_map(|scope| scope.get_mut(name))
            .ok_or_else(|| Self::error(format!("Unknown variable '{name}'."), loc))?;
        if variable.constant {
            return Err(Self::error(
                format!("Cannot assign constant '{name}'."),
                loc,
            ));
        }
        variable.value = value;
        Ok(())
    }

    fn block(&mut self, body: &'a [Statement]) {
        self.scopes.push(BTreeMap::new());
        self.frames.push(Frame::LeaveScope);
        self.frames.push(Frame::Statements(body));
    }

    fn condition(
        &mut self,
        expr: &Expression,
        host: &impl ExpressionContext,
    ) -> Result<bool, EvaluationError> {
        self.eval(expr, host)?
            .truthy()
            .map_err(|message| Self::error(message, &expr.range))
    }

    fn boundary_value(
        &mut self,
        expr: &Expression,
        host: &impl ExpressionContext,
    ) -> Result<Value, EvaluationError> {
        if self.pending_delay.is_none() {
            return self.eval(expr, host);
        }
        let probe = FieldProbe::default();
        let result = self.eval(expr, &probe);
        if probe.0.get() {
            self.require_delay_input()?;
        }
        result
    }

    fn guard(
        &mut self,
        condition: &Expression,
        yes: &'a [Statement],
        no: &'a [Statement],
        host: &impl ExpressionContext,
    ) -> Result<bool, EvaluationError> {
        if self.pending_delay.is_some() && !self.selects_input(yes) && !self.selects_input(no) {
            return self
                .boundary_value(condition, host)?
                .truthy()
                .map_err(|message| Self::error(message, &condition.loc));
        }
        self.condition(condition, host)
    }

    fn count(value: Value, expr: &Expression) -> Result<u64, EvaluationError> {
        value
            .number()
            .and_then(number::ExactNumber::to_safe_integer)
            .map_err(|message| Self::error(message, &expr.range))
    }

    fn control(&mut self, continuing: bool, loc: &SourceLocation) -> Result<(), EvaluationError> {
        while let Some(frame) = self.frames.pop() {
            if let Frame::Loop {
                ref kind,
                exit_depth,
                ..
            } = frame
            {
                self.scopes.truncate(
                    exit_depth + usize::from(continuing && matches!(kind, Loop::For(..))),
                );
                if continuing {
                    self.frames.push(frame);
                }
                return Ok(());
            }
        }
        Err(Self::error("Loop control requires an enclosing loop.", loc))
    }

    fn iteration(
        &mut self,
        kind: Loop<'a>,
        loc: &'a SourceLocation,
        exit_depth: usize,
        host: &impl ExpressionContext,
    ) -> Result<(), EvaluationError> {
        self.evaluator.tick(loc)?;
        let (next, body) = match kind {
            Loop::While(condition, body) => (
                self.guard(condition, body, &[], host)?
                    .then_some((Loop::While(condition, body), None)),
                body,
            ),
            Loop::Repeat(count, body) => (
                (count > 0).then(|| (Loop::Repeat(count - 1, body), None)),
                body,
            ),
            Loop::For(loop_, first) => {
                if !first {
                    self.require_delay_input()?;
                    let value = self.eval(&loop_.update_expr, host)?;
                    self.assign(&loop_.update_var, value, &loop_.update_expr.range)?;
                }
                (
                    self.condition(&loop_.condition, host)?
                        .then_some((Loop::For(loop_, false), None)),
                    loop_.body.as_slice(),
                )
            }
            Loop::RangeFor(loop_, mut values) => (
                values.next().map(|value| {
                    (
                        Loop::RangeFor(loop_, values),
                        Some((loop_.var_name.as_str(), value)),
                    )
                }),
                loop_.body.as_slice(),
            ),
        };
        if let Some((kind, binding)) = next {
            self.frames.push(Frame::Loop {
                kind,
                loc,
                exit_depth,
            });
            if let Some((name, value)) = binding {
                self.scopes.push(BTreeMap::new());
                self.frames.push(Frame::LeaveScope);
                self.declare(name, Value::Number(ExactNumber::from(value)), true, loc)?;
            }
            self.block(body);
        } else {
            self.scopes.truncate(exit_depth);
        }
        Ok(())
    }

    fn statement(
        &mut self,
        statement: &'a Statement,
        host: &impl ExpressionContext,
    ) -> Result<Option<Input<'a>>, EvaluationError> {
        let loc = &statement.loc;
        self.evaluator.tick(loc)?;
        if matches!(
            statement.kind,
            StatementKind::Set { .. }
                | StatementKind::Variable { .. }
                | StatementKind::Assignment { .. }
                | StatementKind::For(_)
        ) || (matches!(statement.kind, StatementKind::Expression(_))
            && !is_delay_statement(statement))
        {
            self.require_delay_input()?;
        }
        match &statement.kind {
            StatementKind::Set { destination, value } => {
                return Ok(Some(Input::Set {
                    destination,
                    value: self.eval(value, host)?,
                }));
            }
            StatementKind::Variable {
                name,
                is_const,
                value,
                ..
            } => {
                let evaluated = self.eval(value, host)?;
                self.declare(name, evaluated, *is_const, &value.range)?;
            }
            StatementKind::Assignment { target, value } => {
                let evaluated = self.eval(value, host)?;
                self.assign(target, evaluated, &value.range)?;
            }
            StatementKind::ActionList { actor, actions } => {
                self.frames.push(Frame::Actions(actor, actions))
            }
            StatementKind::Expression(expr) => {
                if let ExpressionKind::Call { callee, args } = &expr.kind
                    && ["delay", "wait", "wait_until", "wait_for_energy"].contains(&callee.as_str())
                {
                    if args.len() != 1 {
                        return Err(Self::error(
                            format!("{callee} requires one argument."),
                            &expr.range,
                        ));
                    }
                    let value = self.eval(&args[0], host)?;
                    return Ok(Some(match callee.as_str() {
                        "wait" => Input::Wait(value),
                        "wait_until" => Input::WaitUntil(value),
                        "delay" => {
                            let duration_us = value
                                .number()
                                .and_then(ExactNumber::to_microseconds)
                                .map_err(|message| Self::error(message, &args[0].range))?;
                            self.pending_delay.get_or_insert(loc);
                            Input::Delay(duration_us)
                        }
                        _ => Input::WaitForEnergy(value),
                    }));
                }
                self.eval(expr, host)?;
            }
            StatementKind::If {
                condition,
                then_branch,
                else_branch,
            } => {
                let otherwise = else_branch.as_deref().unwrap_or(&[]);
                let branch = if self.guard(condition, then_branch, otherwise, host)? {
                    then_branch
                } else {
                    otherwise
                };
                self.block(branch);
            }
            StatementKind::Repeat { count, body } => {
                let count = Self::count(self.boundary_value(count, host)?, count)?;
                self.frames.push(Frame::Loop {
                    kind: Loop::Repeat(count, body),
                    loc,
                    exit_depth: self.scopes.len(),
                });
            }
            StatementKind::While { condition, body } => self.frames.push(Frame::Loop {
                kind: Loop::While(condition, body),
                loc,
                exit_depth: self.scopes.len(),
            }),
            StatementKind::For(loop_) => {
                let value = self.eval(&loop_.init, host)?;
                let exit_depth = self.scopes.len();
                self.scopes.push(BTreeMap::new());
                self.declare(&loop_.var_name, value, false, &loop_.init.range)?;
                self.frames.push(Frame::Loop {
                    kind: Loop::For(loop_, true),
                    loc,
                    exit_depth,
                });
            }
            StatementKind::RangeFor(loop_) => {
                let mut bound = |expr: &Expression| {
                    self.boundary_value(expr, host)?
                        .number()
                        .and_then(ExactNumber::to_signed_safe_integer)
                        .map_err(|message| Self::error(message, &expr.range))
                };
                let start = bound(&loop_.start)?;
                let end = bound(&loop_.end)? + i64::from(loop_.inclusive);
                self.frames.push(Frame::Loop {
                    kind: Loop::RangeFor(loop_, start..end),
                    loc,
                    exit_depth: self.scopes.len(),
                });
            }
            StatementKind::Break => self.control(false, loc)?,
            StatementKind::Continue => self.control(true, loc)?,
        }
        Ok(None)
    }

    fn require_delay_input(&self) -> Result<(), EvaluationError> {
        if let Some(loc) = self.pending_delay {
            return Err(Self::error(
                "delay() requires a following player input.",
                loc,
            ));
        }
        Ok(())
    }

    /// Freeze an exact input while a second native stage of the same
    /// player press is pending. Its guard and arguments see the opener.
    pub(crate) fn buffer_exact_offset(&mut self, host: &impl ExpressionContext) -> Option<u64> {
        let next = self.selected_followup(host)?;
        if !next.action.params.iter().any(|field| field.key == "after") {
            return None;
        }
        let input = self.next(host).transpose()?;
        let offset = match &input {
            Ok(Occurrence {
                input: Input::Action { params, .. },
                ..
            }) => params
                .iter()
                .find(|(key, _)| *key == "after")
                .and_then(|(_, value)| value.number().ok()?.to_microseconds().ok()),
            _ => None,
        };
        // Surface a diagnostic at the original input before advancing time.
        self.buffered = Some(input);
        Some(offset.unwrap_or_default())
    }

    pub(crate) fn has_buffered_input(&self) -> bool {
        self.buffered.is_some()
    }

    /// Samples only fields actually reached by exact, short-circuit evaluation.
    /// Work is bounded even for empty loops and arbitrarily many zero-time waits.
    pub fn next(
        &mut self,
        host: &impl ExpressionContext,
    ) -> Result<Option<Occurrence<'a>>, EvaluationError> {
        if let Some(input) = self.buffered.take() {
            return input.map(Some);
        }
        while let Some(frame) = self.frames.pop() {
            let (input, loc, origin) = match frame {
                Frame::LeaveScope => {
                    self.scopes.pop();
                    continue;
                }
                Frame::Statements(statements) => {
                    let Some((statement, rest)) = statements.split_first() else {
                        continue;
                    };
                    self.frames.push(Frame::Statements(rest));
                    let Some(input) = self.statement(statement, host)? else {
                        continue;
                    };
                    (input, &statement.loc, InputSource::Statement(statement))
                }
                Frame::Loop {
                    kind,
                    loc,
                    exit_depth,
                } => {
                    self.iteration(kind, loc, exit_depth, host)?;
                    continue;
                }
                Frame::Actions(actor, actions) => {
                    let Some((action, rest)) = actions.split_first() else {
                        continue;
                    };
                    let count = action
                        .count
                        .as_ref()
                        .map_or(Ok(1), |expr| Self::count(self.eval(expr, host)?, expr))?;
                    if count == 0 {
                        return Err(Self::error(
                            "Action repeater must be positive.",
                            &action.loc,
                        ));
                    }
                    self.frames.push(Frame::Actions(actor, rest));
                    self.frames.push(Frame::Action(actor, action, count));
                    continue;
                }
                Frame::Action(actor, action, count) => {
                    self.evaluator.tick(&action.loc)?;
                    if self.pending_delay.is_some()
                        && action.params.iter().any(|field| field.key == "after")
                    {
                        return Err(Self::error(
                            "Cannot combine delay() and after on the same input.",
                            &action.loc,
                        ));
                    }
                    self.pending_delay = None;
                    if count > 1 {
                        self.frames.push(Frame::Action(actor, action, count - 1));
                    }
                    let params = action
                        .params
                        .iter()
                        .map(|field| {
                            let (name, expr) = (&field.key, &field.value);
                            let value = if name == "target" {
                                let ExpressionKind::Identifier(target) = &expr.kind else {
                                    return Err(Self::error(
                                        format!("{name} requires a static identifier."),
                                        &expr.range,
                                    ));
                                };
                                Value::Text(target.clone())
                            } else {
                                self.eval(expr, host)?
                            };
                            Ok((name.as_str(), value))
                        })
                        .collect::<Result<_, EvaluationError>>()?;
                    (
                        Input::Action {
                            actor,
                            action: &action.action,
                            params,
                        },
                        &action.loc,
                        InputSource::Action(action),
                    )
                }
            };
            if self.inputs >= self.max_inputs {
                return Err(EvaluationError {
                    code: validation::DiagnosticCode::ActionLimit,
                    message: format!(
                        "Script input budget exhausted: limit {} inputs (actions, waits and delays).",
                        self.max_inputs
                    ),
                    loc: loc.clone(),
                });
            }
            let index = self.inputs;
            self.inputs += 1;
            return Ok(Some(Occurrence {
                index,
                loc,
                input,
                origin,
            }));
        }
        self.require_delay_input()?;
        Ok(None)
    }
}

fn is_delay_statement(statement: &Statement) -> bool {
    matches!(&statement.kind, StatementKind::Expression(expression)
        if matches!(&expression.kind, ExpressionKind::Call { callee, .. } if callee == "delay"))
}

#[cfg(test)]
#[path = "live_tests.rs"]
mod tests;
