//! Compile the configuration prefix of one monolithic NTE script.

use serde_json::Value;
use std::collections::BTreeMap;

pub use super::actor::CompiledActor;
use super::{
    actor::ActorDraft,
    catalog::Catalog,
    combat, dummy,
    evaluate::{Bindings, Evaluator},
    hurt::{self, CompiledHurtDeclaration},
    incoming::{self, CompiledIncomingEvent},
    interrupt,
    options::{CompiledOptions, compile_options},
    target::compile_target,
    validation::{Diagnostic, DiagnosticCode, validate_bindings},
    *,
};
use crate::{
    execution::ExecutionLimits, simulation::GameActorCombatTransitionEvent,
    simulation::GameActorDamageEvent, simulation::GameActorInterruptEvent,
    simulation::GameDummyCombatEvent, simulation::GameIncomingDamageBasis,
    simulation::GameTargetConfig,
};

#[derive(Clone, Debug)]
pub struct CompiledConfiguration {
    pub options: CompiledOptions,
    pub actors: Vec<CompiledActor>,
    pub targets: Vec<GameTargetConfig>,
    pub active_actor_index: usize,
    pub constants: Bindings,
    pub rotation: Vec<Statement>,
    pub incoming_damage: Vec<(GameActorDamageEvent, SourceLocation)>,
    pub incoming_dummy_sources: BTreeMap<usize, usize>,
    pub incoming_damage_basis: BTreeMap<usize, GameIncomingDamageBasis>,
    pub hurt_declarations: Vec<CompiledHurtDeclaration>,
    pub dummy_combat: Vec<GameDummyCombatEvent>,
    pub interrupt_events: Vec<GameActorInterruptEvent>,
    pub combat_transition_events: Vec<GameActorCombatTransitionEvent>,
    pub authored_incoming: Vec<CompiledIncomingEvent>,
}

pub type SeededIncoming = (
    Vec<GameActorDamageEvent>,
    Vec<SourceLocation>,
    BTreeMap<usize, usize>,
    BTreeMap<usize, GameIncomingDamageBasis>,
);

type AssembledDamage = (
    Vec<(GameActorDamageEvent, SourceLocation)>,
    BTreeMap<usize, usize>,
    BTreeMap<usize, GameIncomingDamageBasis>,
);

impl CompiledConfiguration {
    pub fn has_stochastic_hurt(&self) -> bool {
        self.hurt_declarations.iter().any(|d| d.is_stochastic())
    }

    pub fn sample_incoming_for_seed(
        &self,
        seed: u64,
        max_events: u64,
    ) -> Result<SeededIncoming, Diagnostic> {
        let sampled = hurt::sample_hurt_events(
            &self.hurt_declarations,
            seed,
            self.options.relative_duration_us,
            &self.authored_incoming,
            max_events,
        )?;
        let mut all = Vec::new();
        for (event, loc) in sampled {
            all.push((event, loc, None, None));
        }
        for inc in &self.authored_incoming {
            all.push((
                inc.event.clone(),
                inc.loc.clone(),
                inc.source_target,
                inc.basis,
            ));
        }
        all.sort_by_key(|(event, _, _, _)| event.timestamp_us);

        let mut events = Vec::with_capacity(all.len());
        let mut locations = Vec::with_capacity(all.len());
        let mut sources = BTreeMap::new();
        let mut bases = BTreeMap::new();
        for (i, (event, loc, source_target, basis)) in all.into_iter().enumerate() {
            if let Some(target) = source_target {
                sources.insert(i, target);
            }
            if let Some(b) = basis {
                bases.insert(i, b);
            }
            events.push(event);
            locations.push(loc);
        }
        Ok((events, locations, sources, bases))
    }
}

pub(super) fn declared_actor(
    actors: &[ActorDraft],
    name: &str,
    loc: &SourceLocation,
) -> Result<usize, Diagnostic> {
    actors
        .iter()
        .position(|draft| draft.name == name)
        .ok_or_else(|| failure(format!("Declare '{name} char ...;' first."), loc))
}

pub(super) fn event_time(
    expression: &Expression,
    constants: &Bindings,
    evaluator: &mut Evaluator,
) -> Result<u64, Diagnostic> {
    evaluator
        .evaluate(expression, constants)
        .map_err(Diagnostic::from)?
        .number()
        .and_then(|number| number.to_microseconds())
        .map_err(|error| failure(error, &expression.loc))
}

pub(crate) fn failure(message: String, loc: &SourceLocation) -> Diagnostic {
    Diagnostic {
        code: DiagnosticCode::Configuration,
        message,
        loc: loc.clone(),
    }
}

pub(super) fn incoming_event_limit(max_events: u64, loc: &SourceLocation) -> Diagnostic {
    Diagnostic {
        code: DiagnosticCode::EventLimit,
        message: format!("Incoming damage exceeds the limit of {max_events} events."),
        loc: loc.clone(),
    }
}

pub fn compile_configuration(
    script: &Script,
    tables: &BTreeMap<String, Value>,
) -> Result<CompiledConfiguration, Vec<Diagnostic>> {
    compile_configuration_with_event_limit(script, tables, ExecutionLimits::default().max_events)
}

pub(super) fn compile_configuration_with_event_limit(
    script: &Script,
    tables: &BTreeMap<String, Value>,
    max_events: u64,
) -> Result<CompiledConfiguration, Vec<Diagnostic>> {
    let diagnostics = validate_bindings(script);
    if !diagnostics.is_empty() {
        return Err(diagnostics);
    }
    let options = compile_options(script)?;
    compile(script, tables, options, max_events).map_err(|error| vec![error])
}

fn compile(
    script: &Script,
    tables: &BTreeMap<String, Value>,
    options: CompiledOptions,
    max_events: u64,
) -> Result<CompiledConfiguration, Diagnostic> {
    let start = script
        .options
        .first()
        .map(|o| o.loc.clone())
        .unwrap_or(SourceLocation {
            line: 1,
            column: 1,
            offset: 0,
            length: 0,
        });
    let fail = |message| failure(message, &start);
    let catalog = Catalog::new(tables).map_err(fail)?;
    let mut evaluator = Evaluator::default();
    let mut constants = Bindings::default();
    let mut drafts = Vec::<ActorDraft>::new();
    let mut targets = Vec::new();
    let mut active_actor_index = None;
    let mut rotation = Vec::new();
    let mut rotation_started = false;

    let mut authored_incoming = Vec::new();
    let mut hurt_declarations = Vec::new();
    let mut dummy_combat = Vec::new();
    let mut interrupt_events = Vec::new();
    let mut combat_transition_events = Vec::new();

    for item in script.items() {
        match item {
            ScriptItem::Statement(statement) => {
                if let StatementKind::Set {
                    destination: SetDestination::LacrimosaTechnique,
                    value,
                } = &statement.kind
                {
                    if rotation_started {
                        return Err(failure(
                            "Lacrimosa's technique must be set before rotation.".into(),
                            &statement.loc,
                        ));
                    }
                    let draft = drafts
                        .iter_mut()
                        .find(|draft| draft.name == "lacrimosa")
                        .ok_or_else(|| {
                            failure(
                                "Declare Lacrimosa before setting her technique.".into(),
                                &statement.loc,
                            )
                        })?;
                    draft.set_technique(value)?;
                } else if !rotation_started
                    && let StatementKind::Variable {
                        name,
                        is_const: true,
                        value,
                    } = &statement.kind
                {
                    let value = evaluator
                        .evaluate(value, &constants)
                        .map_err(Diagnostic::from)?;
                    value
                        .number()
                        .map_err(|message| failure(message, &statement.loc))?;
                    constants.0.insert(name.clone(), value);
                } else {
                    rotation_started = true;
                    rotation.push(statement.clone());
                }
            }
            ScriptItem::Declaration(declaration) => {
                if rotation_started {
                    return Err(failure(
                        "Configuration must precede rotation.".into(),
                        &declaration.loc,
                    ));
                }
                match &declaration.kind {
                    DeclarationKind::Incoming { .. } => {
                        let compiled = incoming::compile(
                            declaration,
                            &drafts,
                            targets.len(),
                            &constants,
                            &mut evaluator,
                        )?;
                        authored_incoming.push(compiled);
                        continue;
                    }
                    DeclarationKind::Hurt { .. } => {
                        let compiled =
                            hurt::compile(declaration, &drafts, &constants, &mut evaluator)?;
                        hurt_declarations.push(compiled);
                        continue;
                    }
                    DeclarationKind::Dummy { .. } => {
                        let compiled = dummy::compile(
                            declaration,
                            &drafts,
                            targets.len(),
                            &constants,
                            &mut evaluator,
                        )?;
                        dummy_combat.push(compiled);
                        continue;
                    }
                    DeclarationKind::Interrupt { .. } => {
                        let compiled =
                            interrupt::compile(declaration, &drafts, &constants, &mut evaluator)?;
                        interrupt_events.push(compiled);
                        continue;
                    }
                    DeclarationKind::Combat { .. } => {
                        let compiled =
                            combat::compile(declaration, &drafts, &constants, &mut evaluator)?;
                        combat_transition_events.push(compiled);
                        continue;
                    }
                    _ => {}
                }
                apply_declaration(
                    declaration,
                    &catalog,
                    &constants,
                    &mut evaluator,
                    &mut drafts,
                    &mut targets,
                    &mut active_actor_index,
                )?;
            }
        }
    }
    if drafts.is_empty() {
        return Err(fail("Declare at least one character.".into()));
    }
    if targets.is_empty() {
        return Err(fail("Declare at least one target.".into()));
    }
    let active_actor_index = active_actor_index
        .ok_or_else(|| fail("Declare active <character> before rotation.".into()))?;

    let team_has_three_elements =
        crate::gear::source_stats::has_three_elements(drafts.iter().map(ActorDraft::character_id))
            .map_err(fail)?;
    let actors = drafts
        .into_iter()
        .map(|draft| draft.finish(tables, options.puka, team_has_three_elements))
        .collect::<Result<Vec<_>, _>>()?;

    let (incoming_damage, incoming_dummy_sources, incoming_damage_basis) =
        assemble_initial_damage(&hurt_declarations, &authored_incoming, &options, max_events)?;

    dummy_combat.sort_by_key(|e| e.timestamp_us());
    interrupt_events.sort_by_key(|e| e.timestamp_us);
    combat_transition_events.sort_by_key(|e| e.timestamp_us);

    Ok(CompiledConfiguration {
        options,
        actors,
        targets,
        active_actor_index,
        constants,
        rotation,
        incoming_damage,
        incoming_dummy_sources,
        incoming_damage_basis,
        hurt_declarations,
        dummy_combat,
        interrupt_events,
        combat_transition_events,
        authored_incoming,
    })
}

fn assemble_initial_damage(
    hurt_declarations: &[CompiledHurtDeclaration],
    authored_incoming: &[CompiledIncomingEvent],
    options: &CompiledOptions,
    max_events: u64,
) -> Result<AssembledDamage, Diagnostic> {
    let sampled_hurt = hurt::sample_hurt_events(
        hurt_declarations,
        options.seed,
        options.relative_duration_us,
        authored_incoming,
        max_events,
    )?;
    let mut all_damage = Vec::new();
    for (event, loc) in sampled_hurt {
        all_damage.push((event, None, None, loc));
    }
    for inc in authored_incoming {
        all_damage.push((
            inc.event.clone(),
            inc.source_target,
            inc.basis,
            inc.loc.clone(),
        ));
    }
    all_damage.sort_by_key(|(event, _, _, _)| event.timestamp_us);

    let mut incoming_damage = Vec::with_capacity(all_damage.len());
    let mut incoming_dummy_sources = BTreeMap::new();
    let mut incoming_damage_basis = BTreeMap::new();

    for (i, (event, source_target, basis, loc)) in all_damage.into_iter().enumerate() {
        if let Some(target) = source_target {
            incoming_dummy_sources.insert(i, target);
        }
        if let Some(b) = basis {
            incoming_damage_basis.insert(i, b);
        }
        incoming_damage.push((event, loc));
    }
    Ok((
        incoming_damage,
        incoming_dummy_sources,
        incoming_damage_basis,
    ))
}

fn apply_declaration(
    declaration: &Declaration,
    catalog: &Catalog,
    constants: &Bindings,
    evaluator: &mut Evaluator,
    drafts: &mut Vec<ActorDraft>,
    targets: &mut Vec<GameTargetConfig>,
    active: &mut Option<usize>,
) -> Result<(), Diagnostic> {
    let fail = |message| failure(message, &declaration.loc);
    let owner = match &declaration.kind {
        DeclarationKind::Character { .. } => {
            crate::simulation::validate_party_size(drafts.len() + 1).map_err(fail)?;
            drafts.push(ActorDraft::new(
                declaration,
                drafts.len(),
                catalog,
                constants,
                evaluator,
            )?);
            return Ok(());
        }
        DeclarationKind::Target { .. } => {
            crate::simulation::validate_target_count(
                targets.len() + 1,
                crate::execution::ExecutionLimits::default().max_events,
            )
            .map_err(fail)?;
            targets.push(compile_target(
                declaration,
                targets.len(),
                constants,
                evaluator,
            )?);
            return Ok(());
        }
        DeclarationKind::Weapon { actor, .. }
        | DeclarationKind::Cartridge { actor, .. }
        | DeclarationKind::Stats { actor, .. }
        | DeclarationKind::Active { actor } => actor,
        DeclarationKind::Hurt { .. }
        | DeclarationKind::Incoming { .. }
        | DeclarationKind::Dummy { .. }
        | DeclarationKind::Interrupt { .. }
        | DeclarationKind::Combat { .. } => {
            return Ok(());
        }
    };
    let index = declared_actor(drafts, owner, &declaration.loc)?;
    match &declaration.kind {
        DeclarationKind::Active { .. } => {
            if active.replace(index).is_some() {
                return Err(fail("Declare active exactly once.".into()));
            }
            Ok(())
        }
        DeclarationKind::Stats { pairs, .. } => drafts[index].stats(pairs, constants, evaluator),
        _ => drafts[index].equip(declaration, catalog, constants, evaluator),
    }
}
