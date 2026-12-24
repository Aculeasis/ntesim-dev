//! Read-only view of control flow up to the next possible player input.
use super::*;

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
        let mut evaluator = Evaluator::new(rotation.evaluator.remaining());
        let context = Context {
            scopes: &rotation.scopes[..self.scope.depth],
            preview_counters: &self.scope.counters,
            host,
        };
        self.action
            .params
            .iter()
            .filter(|field| include(&field.key))
            .map(|field| {
                Some((
                    field.key.as_str(),
                    evaluator.evaluate(&field.value, &context).ok()?,
                ))
            })
            .collect()
    }
}

#[derive(Clone, Copy, Default)]
enum Branch {
    #[default]
    Completion,
    Deferred,
    Action(usize),
    Decision(usize),
}

struct Decision<'a> {
    condition: &'a Expression,
    scope: Scope<'a>,
    yes: Branch,
    no: Branch,
}

#[derive(Default)]
pub(crate) struct ConditionalFollowup<'a> {
    root: Branch,
    pub(crate) probes: BTreeMap<usize, FollowupAction<'a>>,
    decisions: Vec<Decision<'a>>,
    pub(crate) actions: Vec<FollowupAction<'a>>,
}

impl<'a> ConditionalFollowup<'a> {
    // When a range runs out of speculative work, collect possible openings
    // without unrolling it. Only an exact live selection of the same input
    // at its own gate may use one of these probes.
    fn probe_block(&mut self, body: &'a [Statement], scope: &Scope<'a>) {
        for statement in body {
            match &statement.kind {
                StatementKind::ActionList { actor, actions } => {
                    let action = &actions[0];
                    self.probes
                        .entry(action.loc.offset)
                        .or_insert_with(|| FollowupAction {
                            actor,
                            action,
                            scope: scope.clone(),
                        });
                }
                StatementKind::If {
                    then_branch,
                    else_branch,
                    ..
                } => {
                    self.probe_block(then_branch, scope);
                    if let Some(body) = else_branch {
                        self.probe_block(body, scope);
                    }
                }
                StatementKind::While { body, .. } | StatementKind::Repeat { body, .. } => {
                    self.probe_block(body, scope);
                }
                StatementKind::RangeFor(loop_) => self.probe_block(&loop_.body, scope),
                _ => {}
            }
        }
    }

    pub(crate) fn selected<T>(
        &self,
        rotation: &Rotation<'a>,
        host: &impl ExpressionContext,
        output: impl FnOnce(&FollowupAction<'a>) -> T,
    ) -> Option<T> {
        let mut evaluator = Evaluator::new(rotation.evaluator.remaining());
        let mut branch = self.root;
        loop {
            match branch {
                Branch::Completion => return None,
                Branch::Deferred => return rotation.selected_followup(host).as_ref().map(output),
                Branch::Action(action) => return Some(output(&self.actions[action])),
                Branch::Decision(index) => {
                    let choice = &self.decisions[index];
                    let context = Context {
                        scopes: &rotation.scopes[..choice.scope.depth],
                        preview_counters: &choice.scope.counters,
                        host,
                    };
                    branch = if evaluator
                        .evaluate(choice.condition, &context)
                        .ok()?
                        .truthy()
                        .ok()?
                    {
                        choice.yes
                    } else {
                        choice.no
                    };
                }
            }
        }
    }
}

// Unresolved exits are filled in when the next statement is known. A
// boundary leaves these exits pointing at ordinary completion.
enum Exit {
    Root,
    Yes(usize),
    No(usize),
}

#[derive(Default)]
struct LoopExits {
    breaks: Vec<Exit>,
    continues: Vec<Exit>,
}

impl LoopExits {
    fn count(&self) -> usize {
        self.breaks.len() + self.continues.len()
    }
}

struct Preview<'r, 'a, H> {
    host: Option<&'r H>,
    work: Evaluator,
    ranges: BTreeMap<usize, Evaluator>,
    deferred: usize,
    evidence: usize,
    rotation: &'r Rotation<'a>,
    plan: ConditionalFollowup<'a>,
    pending: Vec<Exit>,
    plain_actions: BTreeMap<usize, usize>,
}

impl<'a> Rotation<'a> {
    pub(crate) fn conditional_followup(&self) -> Option<ConditionalFollowup<'a>> {
        self.preview(None::<&evaluate::EmptyContext>)
    }

    pub(super) fn selects_input(&self, body: &'a [Statement]) -> bool {
        self.selects_in(body, &Scope::current(self.scopes.len()))
    }

    fn selects_in(&self, body: &'a [Statement], scope: &Scope<'a>) -> bool {
        let mut preview = Preview::new(self, None::<&evaluate::EmptyContext>);
        let mut exits = LoopExits::default();
        preview.block(body, scope, &mut exits);
        preview.evidence + exits.count() > 0
    }

    pub(super) fn selected_followup(
        &self,
        host: &impl ExpressionContext,
    ) -> Option<FollowupAction<'a>> {
        self.preview(Some(host))?.actions.pop()
    }

    fn preview(&self, host: Option<&impl ExpressionContext>) -> Option<ConditionalFollowup<'a>> {
        let mut preview = Preview::new(self, host);
        let mut scope = Scope::current(self.scopes.len());
        let mut exits = LoopExits::default();
        for frame in self.frames.iter().rev() {
            match frame {
                Frame::LeaveScope => scope.depth -= 1,
                Frame::Loop {
                    kind, exit_depth, ..
                } => {
                    preview.pending.append(&mut exits.continues);
                    if !preview.pending.is_empty() {
                        match kind {
                            Loop::Repeat(0, _) => {}
                            Loop::Repeat(_, body) => preview.repeat(body, &scope),
                            Loop::RangeFor(loop_, values) => {
                                preview.range(loop_, values.clone(), &mut scope)
                            }
                            Loop::While(condition, body) => {
                                preview.while_loop(condition, body, &scope)
                            }
                            Loop::For(..) => preview.pending.clear(),
                        }
                    }
                    scope.depth = *exit_depth;
                    preview.pending.append(&mut exits.breaks);
                }
                _ if preview.pending.is_empty() => {}
                Frame::Action(actor, action, _) => preview.action(actor, action, &scope),
                Frame::Actions(actor, actions) => {
                    if let Some(action) = actions.first() {
                        preview.action(actor, action, &scope);
                    }
                }
                Frame::Statements(body) => preview.block(body, &scope, &mut exits),
            }
            if preview.pending.is_empty() && exits.breaks.is_empty() && exits.continues.is_empty() {
                break;
            }
        }
        (!preview.plan.probes.is_empty() || !preview.plan.actions.is_empty())
            .then_some(preview.plan)
    }
}

impl<'r, 'a, H: ExpressionContext> Preview<'r, 'a, H> {
    fn new(rotation: &'r Rotation<'a>, host: Option<&'r H>) -> Self {
        Self {
            host,
            work: Evaluator::new(rotation.evaluator.remaining()),
            ranges: BTreeMap::new(),
            deferred: 0,
            evidence: 0,
            rotation,
            plan: ConditionalFollowup::default(),
            pending: vec![Exit::Root],
            plain_actions: BTreeMap::new(),
        }
    }

    fn link(&mut self, branch: Branch) {
        for exit in self.pending.drain(..) {
            match exit {
                Exit::Root => self.plan.root = branch,
                Exit::Yes(i) => self.plan.decisions[i].yes = branch,
                Exit::No(i) => self.plan.decisions[i].no = branch,
            }
        }
    }

    fn action(&mut self, actor: &'a str, action: &'a ActionInvocation, scope: &Scope<'a>) {
        self.evidence += 1;
        let index = self.plan.actions.len();
        // Repeated visits without parameters require only one gate query.
        if action.params.is_empty() {
            let previous = *self.plain_actions.entry(action.loc.offset).or_insert(index);
            if previous != index {
                self.link(Branch::Action(previous));
                return;
            }
        }
        self.plan.actions.push(FollowupAction {
            actor,
            action,
            scope: scope.clone(),
        });
        self.link(Branch::Action(index));
    }

    fn evaluate(
        &mut self,
        expr: &Expression,
        scope: &Scope<'a>,
        host: &impl ExpressionContext,
    ) -> Option<Value> {
        let context = Context {
            scopes: &self.rotation.scopes[..scope.depth],
            preview_counters: &scope.counters,
            host,
        };
        if self.host.is_none() && scope.counters.is_empty() {
            return Evaluator::new(self.rotation.evaluator.remaining())
                .evaluate(expr, &context)
                .ok();
        }
        let result = self.work.evaluate(expr, &context);
        if result
            .as_ref()
            .is_err_and(|e| e.code == validation::DiagnosticCode::WorkLimit)
        {
            self.defer();
        }
        result.ok()
    }

    fn defer(&mut self) {
        self.link(Branch::Deferred);
        self.deferred += 1;
    }

    fn bound(&mut self, expr: &Expression, scope: &Scope<'a>) -> Option<i64> {
        self.evaluate(expr, scope, &evaluate::EmptyContext)?
            .number()
            .ok()?
            .to_signed_safe_integer()
            .ok()
    }

    fn split(&mut self, condition: &'a Expression, scope: &Scope<'a>) -> (Vec<Exit>, bool) {
        // Lexical choices, including short-circuited reads, do not introduce
        // observation boundaries. Only a live guard can do that.
        let remaining = self.work.remaining();
        let probe = FieldProbe::default();
        let selected = self
            .evaluate(condition, scope, &probe)
            .and_then(|v| v.truthy().ok());
        let live = probe.0.get();
        if self.pending.is_empty() || (!live && selected.is_none()) {
            self.pending.clear();
            return (Vec::new(), false);
        }
        let selected = match (selected, self.host) {
            (None, Some(host)) => {
                // The lexical probe stopped at a live read. Charge the real
                // expression once, including that prefix.
                self.work = Evaluator::new(remaining);
                let Some(value) = self
                    .evaluate(condition, scope, host)
                    .and_then(|v| v.truthy().ok())
                else {
                    self.pending.clear();
                    return (Vec::new(), false);
                };
                Some(value)
            }
            (value, _) => value,
        };
        let otherwise = match selected {
            Some(true) => Vec::new(),
            Some(false) => std::mem::take(&mut self.pending),
            None => {
                let index = self.plan.decisions.len();
                self.plan.decisions.push(Decision {
                    condition,
                    scope: scope.clone(),
                    yes: Branch::Completion,
                    no: Branch::Completion,
                });
                self.link(Branch::Decision(index));
                self.pending.push(Exit::Yes(index));
                vec![Exit::No(index)]
            }
        };
        (otherwise, live)
    }

    fn repeat(&mut self, body: &'a [Statement], scope: &Scope<'a>) {
        // A pass with no boundary, input or write has the same outcome on
        // every remaining iteration.
        let mut exits = LoopExits::default();
        self.block(body, scope, &mut exits);
        self.pending.append(&mut exits.continues);
        self.pending.append(&mut exits.breaks);
    }

    fn range(
        &mut self,
        loop_: &'a RangeForStatement,
        values: std::ops::Range<i64>,
        scope: &mut Scope<'a>,
    ) {
        let key = loop_.start.loc.offset;
        // Each range contributes one trial allowance to the speculative
        // walk. A later visit with new bindings can also spend the enclosing
        // walk's remaining work. Never renew a budget per iteration.
        // On a selected path all nested loops share the trial budget.
        let use_local = self.host.is_none()
            && self
                .ranges
                .get(&key)
                .is_none_or(|local| local.remaining() >= self.work.remaining());
        let outer = use_local.then(|| {
            let inner = self
                .ranges
                .remove(&key)
                .unwrap_or_else(|| Evaluator::new(self.rotation.evaluator.remaining()));
            std::mem::replace(&mut self.work, inner)
        });
        let mut exits = LoopExits::default();
        for next in values {
            if self.pending.is_empty() {
                break;
            }
            let deferred = self.deferred;
            scope.counters.push((&loop_.var_name, next));
            if self.work.tick(&loop_.start.loc).is_err() {
                self.defer();
            } else {
                self.block(&loop_.body, scope, &mut exits);
            }
            if self.host.is_none() && self.deferred != deferred {
                self.plan.probe_block(&loop_.body, scope);
            }
            scope.counters.pop();
            self.pending.append(&mut exits.continues);
        }
        self.pending.append(&mut exits.breaks);
        if let Some(outer) = outer {
            self.ranges
                .insert(key, std::mem::replace(&mut self.work, outer));
        }
    }

    fn while_loop(&mut self, condition: &'a Expression, body: &'a [Statement], scope: &Scope<'a>) {
        let mut exits = LoopExits::default();
        let (otherwise, live) = self.split(condition, scope);
        let evidence = self.evidence;
        self.block(body, scope, &mut exits);
        // A true pass without a boundary or input would spin in place.
        self.pending = otherwise;
        if live
            && evidence == self.evidence
            && exits.count() == 0
            && (self.host.is_none() || !self.rotation.selects_in(body, scope))
        {
            self.pending.clear();
        }
        self.pending.append(&mut exits.breaks);
    }

    fn block(&mut self, body: &'a [Statement], scope: &Scope<'a>, exits: &mut LoopExits) {
        for statement in body {
            if self.pending.is_empty() {
                return;
            }
            if (self.host.is_some() || !scope.counters.is_empty())
                && self.work.tick(&statement.loc).is_err()
            {
                self.defer();
                return;
            }
            match &statement.kind {
                StatementKind::ActionList { actor, actions } => {
                    self.action(actor, &actions[0], scope)
                }
                StatementKind::Repeat { count, body } => match self.bound(count, scope) {
                    Some(0) => {}
                    Some(n) if n > 0 => self.repeat(body, scope),
                    _ => self.pending.clear(),
                },
                StatementKind::RangeFor(loop_) => {
                    match (
                        self.bound(&loop_.start, scope),
                        self.bound(&loop_.end, scope),
                    ) {
                        (Some(start), Some(end)) => self.range(
                            loop_,
                            start..end + i64::from(loop_.inclusive),
                            &mut scope.clone(),
                        ),
                        _ => self.pending.clear(),
                    }
                }
                StatementKind::If {
                    condition,
                    then_branch,
                    else_branch,
                } => {
                    let (mut otherwise, live) = self.split(condition, scope);
                    let alternative = if self.pending.is_empty() {
                        then_branch.as_slice()
                    } else {
                        else_branch.as_deref().unwrap_or(&[])
                    };
                    let evidence = self.evidence + exits.count();
                    self.block(then_branch, scope, exits);
                    if let Some(body) = else_branch {
                        std::mem::swap(&mut self.pending, &mut otherwise);
                        self.block(body, scope, exits);
                    }
                    self.pending.append(&mut otherwise);
                    // The live guard itself was an observation if neither
                    // arm could choose an input or a loop transfer.
                    if live
                        && evidence == self.evidence + exits.count()
                        && (self.host.is_none() || !self.rotation.selects_in(alternative, scope))
                    {
                        self.pending.clear();
                    }
                }
                StatementKind::While { condition, body } => self.while_loop(condition, body, scope),
                StatementKind::Break => {
                    exits.breaks.append(&mut self.pending);
                }
                StatementKind::Continue => {
                    exits.continues.append(&mut self.pending);
                }
                _ if is_delay_statement(statement) => self.evidence += 1,
                _ => self.pending.clear(),
            }
        }
    }
}
