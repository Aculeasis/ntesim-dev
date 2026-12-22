//! Eager and live descriptors share the same command identity and bounded cache.
use super::{
    CompiledConfiguration, ExecutionLimits, GameActionCommand, GameScenarioRequest,
    PreparedSourceScenario, actions,
};

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct ActionCacheKey {
    actor: usize,
    command: GameActionCommand,
    descriptor: usize,
    approach: bool,
    plunge: Option<crate::simulation::GamePlungeInput>,
    target: Option<usize>,
    direction: Option<crate::simulation::GameDashDirection>,
    hold: Option<crate::simulation::GameHoldInput>,
    branch: Option<crate::simulation::GameBranchInput>,
    linko_sync: Option<Vec<Option<usize>>>,
    critical: bool,
    parry: bool,
}

type CachedAction = Result<std::sync::Arc<ResolvedActionDescriptor>, String>;

#[derive(Clone, Debug)]
pub(super) struct ResolvedActionDescriptor {
    pub(super) projected_command: GameActionCommand,
    pub(super) replay_command: GameActionCommand,
    pub(super) packet: Option<crate::simulation::metadata::SharedPacketMetadata>,
    pub(super) talent_receipts: Vec<serde_json::Value>,
}

impl ActionCacheKey {
    fn new(
        actor: usize,
        descriptor: usize,
        command: GameActionCommand,
        params: &actions::Parameters,
    ) -> Self {
        Self {
            actor,
            command,
            descriptor,
            approach: params.approach,
            plunge: params.plunge,
            target: params.target,
            direction: params.direction,
            hold: params.hold,
            branch: params.branch,
            linko_sync: params.linko_sync.clone(),
            critical: params.critical,
            parry: params.parry,
        }
    }
}
pub(super) fn normalize(command: &mut GameActionCommand, actor: usize) -> Result<(), String> {
    match command {
        GameActionCommand::InvokeAbility {
            timestamp_us,
            actor_index,
            ..
        }
        | GameActionCommand::PlayerInput {
            timestamp_us,
            actor_index,
            ..
        } => {
            *timestamp_us = 0;
            *actor_index = actor;
        }
        GameActionCommand::SwitchActor {
            timestamp_us,
            target_actor_index,
            ..
        } => {
            *timestamp_us = 0;
            *target_actor_index = actor;
        }
        _ => return Err("Invalid public action descriptor.".into()),
    }
    Ok(())
}

pub(super) struct ActionCache {
    primary: crate::simulation::talents::PrimaryLevels,
    descriptor_ids: Vec<std::collections::BTreeMap<String, usize>>,
    entries: std::sync::RwLock<ntesim_core::fast_hash::FastHashMap<ActionCacheKey, CachedAction>>,
}
impl ActionCache {
    pub(super) fn prepare(
        config: &CompiledConfiguration,
        request: &GameScenarioRequest,
        limits: &ExecutionLimits,
        required_actions: &std::collections::BTreeSet<(usize, &str)>,
        max_actions: usize,
        primary: crate::simulation::talents::PrimaryLevels,
    ) -> Self {
        let mut initial_cache = ntesim_core::fast_hash::FastHashMap::default();
        let mut descriptor_ids = Vec::with_capacity(config.actors.len());
        let initial_state = (!required_actions.is_empty()).then(|| {
            crate::simulation::state::GameSimulatorState::new_with_seed(
                request,
                request.seed,
                true,
                None,
            )
        });
        for (actor_index, actor) in config.actors.iter().enumerate() {
            let mut ids = std::collections::BTreeMap::new();
            for (descriptor_id, (name, descriptor)) in
                actor.projection.public_actions.iter().enumerate()
            {
                ids.insert(name.clone(), descriptor_id);
                if !required_actions.contains(&(actor_index, name.as_str()))
                    || initial_cache.len() >= max_actions
                {
                    continue;
                }
                #[cfg(feature = "performance-diagnostics")]
                let _span = crate::performance::Span::new("source.eager_descriptor");
                let mut command = match crate::registry::source_command(
                    request,
                    &request.actors[actor_index],
                    &initial_state
                        .as_ref()
                        .expect("required action has initial state")
                        .actors[actor_index],
                    &descriptor.command,
                    descriptor.command.timestamp_us(),
                ) {
                    Ok(cmd) => cmd,
                    Err(_) => continue,
                };
                if normalize(&mut command, actor_index).is_err() {
                    continue;
                }
                let params = actions::Parameters::default();
                let key = ActionCacheKey::new(actor_index, descriptor_id, command, &params);
                let resolution = compute(request, limits, &key.command, &params, &primary);
                initial_cache.insert(key, resolution.map(std::sync::Arc::new));
            }
            descriptor_ids.push(ids);
        }
        Self {
            primary,
            descriptor_ids,
            entries: std::sync::RwLock::new(initial_cache),
        }
    }
    pub(super) fn resolve(
        &self,
        program: &PreparedSourceScenario,
        actor: usize,
        name: &str,
        command: GameActionCommand,
        params: &actions::Parameters,
    ) -> CachedAction {
        #[cfg(feature = "performance-diagnostics")]
        let _span = crate::performance::Span::new("source.resolve_action");
        let key = ActionCacheKey::new(actor, self.descriptor_ids[actor][name], command, params);
        {
            let cache = self
                .entries
                .read()
                .map_err(|_| "Action cache lock poisoned")?;
            if let Some(cached) = cache.get(&key) {
                return cached.clone();
            }
        }
        let resolution = compute(
            &program.request,
            &program.limits,
            &key.command,
            params,
            &self.primary,
        )
        .map(std::sync::Arc::new);
        let mut cache = self
            .entries
            .write()
            .map_err(|_| "Action cache lock poisoned")?;
        if cache.len() < program.source_limits.max_actions {
            cache.insert(key, resolution.clone());
        }
        resolution
    }
}
fn compute(
    request: &GameScenarioRequest,
    limits: &ExecutionLimits,
    command: &GameActionCommand,
    params: &actions::Parameters,
    primary: &crate::simulation::talents::PrimaryLevels,
) -> Result<ResolvedActionDescriptor, String> {
    #[cfg(feature = "performance-diagnostics")]
    let _span = crate::performance::Span::new("source.compute_descriptor");
    let mut selected = request.clone();
    if params.approach {
        selected.approach_inputs.insert(0);
    }
    if let Some(plunge) = params.plunge {
        selected.plunge_inputs.insert(0, plunge);
    }
    if let Some(target) = params.target {
        selected.aim_targets.insert(0, target);
    }
    if let Some(direction) = params.direction {
        selected.dash_directions.insert(0, direction);
    }
    if let Some(hold) = params.hold {
        if !matches!(command, GameActionCommand::InvokeAbility { .. })
            && !(matches!(command, GameActionCommand::SwitchActor { .. })
                && params.branch.is_some())
        {
            return Err("hold requires an ability input.".into());
        }
        selected.hold_inputs.insert(0, hold);
    }
    if let Some(branch) = params.branch {
        selected.branch_inputs.insert(0, branch);
    }
    if let Some(sync) = &params.linko_sync {
        selected.linko_sync_inputs.insert(0, sync.clone());
    }
    selected.actions.push(command.clone());
    if params.parry {
        selected
            .parry_events
            .push(crate::simulation::GameActorParryEvent::AfterAction { command_index: 0 });
    }
    let (prepared, talent_receipts, packets) =
        super::super::prepare_actions(&selected, limits, primary)?;
    Ok(ResolvedActionDescriptor {
        projected_command: prepared.actions[0].clone(),
        replay_command: selected.actions[0].clone(),
        packet: packets[0].clone(),
        talent_receipts,
    })
}
