use super::config::GearProcConfig;
use std::sync::{Arc, OnceLock};

/// A prepared party has fixed equipment and elements. Lazy projections keep
/// unsupported parameters dormant until the first input or hit that uses them.
#[derive(Debug, Default)]
pub(crate) struct PreparedGear {
    pub(super) damage_effects: Box<[super::dispatch::DamageEffect]>,
    arc_projection: OnceLock<Result<super::arc::Arc, String>>,
    pub(super) atk_percent_projection: OnceLock<super::source_stats::AtkPercent>,
}

impl PreparedGear {
    pub(crate) fn new(config: &crate::simulation::GameActorConfig) -> Arc<Self> {
        Arc::new(Self {
            damage_effects: super::dispatch::damage_effects(config),
            ..Default::default()
        })
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct RuntimeState {
    pub(super) prepared: Arc<PreparedGear>,
    pub(crate) good_boy: crate::weapons::good_boy::State,
    pub(crate) noros: crate::weapons::noros::State,
    pub(crate) oraora: crate::weapons::oraora::State,
    pub(crate) mind_royale: crate::weapons::mind_royale::State,
    pub(crate) motor_candy: crate::weapons::motor_candy::State,
    pub(crate) demon_blade: crate::weapons::demon_blade::State,
    pub(crate) knight_candy: crate::weapons::knight_candy::State,
    pub(crate) moon: crate::weapons::moon::State,
    pub(crate) bopu: crate::weapons::bopu::State,
    pub(crate) spider: crate::weapons::spider::State,
    pub(crate) bit_game: crate::weapons::bit_game::State,
    pub(crate) marching_beyond_time: crate::weapons::marching_beyond_time::State,
    pub(crate) be_happy: crate::weapons::be_happy::State,
    pub(crate) nakupeda: Option<crate::weapons::nakupeda::State>,
    pub(crate) jingmotingyuan: Option<crate::weapons::jingmotingyuan::arc::State>,
    pub(crate) bittercake: crate::weapons::bittercake::State,
    pub(crate) whale: crate::weapons::whale::State,
    pub(crate) tiger_tally: crate::weapons::tiger_tally::State,
    pub(crate) rishi: crate::weapons::rishi::State,
    pub(crate) police_rat: crate::weapons::police_rat::State,
    pub(crate) black_book: crate::weapons::black_book::State,
    pub(crate) echoes_on_hold: crate::weapons::echoes_on_hold::State,
    pub(crate) quiet_manor_attacks: std::collections::BTreeSet<usize>,
}

impl RuntimeState {
    /// A failed speculative draw drops the companion seed. Its ordinary
    /// execution will report an error if the same failure is reached there.
    pub(crate) fn matches_group_selections(&self, seed: u64, slot: usize) -> bool {
        self.jingmotingyuan
            .as_ref()
            .is_none_or(|garden| garden.matches_selections(seed, slot).unwrap_or(false))
    }

    /// Equipment configuration is fixed for this actor throughout the run.
    pub(crate) fn projected_arc(
        &self,
        config: &crate::simulation::GameActorConfig,
    ) -> Result<super::arc::Arc, String> {
        self.prepared
            .arc_projection
            .get_or_init(|| super::arc::Arc::project(config))
            .clone()
    }
}

pub(crate) fn initialize_runtime(
    config: &crate::simulation::GameActorConfig,
    actor_index: usize,
    seed: u64,
    record_detail: bool,
    prepared: Option<&Arc<PreparedGear>>,
) -> Result<RuntimeState, String> {
    let mut runtime = RuntimeState {
        prepared: prepared
            .cloned()
            .unwrap_or_else(|| PreparedGear::new(config)),
        ..Default::default()
    };
    if config
        .gear_procs
        .iter()
        .any(|proc| matches!(proc, GearProcConfig::Nakupeda { .. }))
    {
        runtime.nakupeda = Some(crate::weapons::nakupeda::State::new(
            seed,
            actor_index,
            record_detail,
        )?);
    }
    if config
        .gear_procs
        .iter()
        .any(|proc| matches!(proc, GearProcConfig::JingmotingyuanCrit { .. }))
    {
        runtime.jingmotingyuan = Some(crate::weapons::jingmotingyuan::arc::State::new(
            seed,
            actor_index,
            record_detail,
        )?);
    }
    Ok(runtime)
}

pub(crate) fn validate_rng_selectors(
    request: &crate::simulation::GameScenarioRequest,
) -> Result<(), String> {
    let Some(policy) = &request.stochastic_crit else {
        return Ok(());
    };
    for (index, actor) in request.actors.iter().enumerate() {
        if actor
            .gear_procs
            .iter()
            .any(|proc| matches!(proc, GearProcConfig::JingmotingyuanCrit { .. }))
            && policy
                .actor_sequences
                .values()
                .any(|sequence| *sequence == crate::weapons::jingmotingyuan::arc::selector(index))
        {
            return Err("Silent Garden proc RNG selector collides with stochastic_crit".into());
        }
        if actor
            .gear_procs
            .iter()
            .any(|proc| matches!(proc, GearProcConfig::Nakupeda { .. }))
        {
            let selector = crate::weapons::nakupeda::rng_selector(index)?;
            if policy
                .actor_sequences
                .values()
                .any(|sequence| *sequence == selector)
            {
                return Err(format!(
                    "Nacupeda proc RNG selector {selector} collides with stochastic_crit"
                ));
            }
        }
    }
    Ok(())
}

pub(crate) fn proc_rng_receipts(
    _request: &crate::simulation::GameScenarioRequest,
    actors: &[crate::simulation::state::ActorRuntime],
) -> Result<Vec<serde_json::Value>, String> {
    actors
        .iter()
        .enumerate()
        .flat_map(|(actor_index, actor)| {
            [
                actor.equipment.nakupeda.as_ref().map(|state| &state.rng),
                actor
                    .equipment
                    .jingmotingyuan
                    .as_ref()
                    .map(|state| &state.rng),
            ]
            .into_iter()
            .flatten()
            .map(move |rng| (actor_index, rng))
        })
        .map(|(actor_index, rng)| {
            Ok(serde_json::json!({
                "actor_index": actor_index,
                "rng": crate::weapons::nakupeda::rng_snapshot(rng)?
            }))
        })
        .collect()
}

pub(crate) fn take_proc_selection_receipts(
    actors: &mut [crate::simulation::state::ActorRuntime],
) -> Vec<crate::simulation::GameProcSelectionReceipt> {
    let mut receipts = actors
        .iter_mut()
        .flat_map(|actor| {
            [
                actor
                    .equipment
                    .nakupeda
                    .as_mut()
                    .and_then(|state| state.receipts.take()),
                actor
                    .equipment
                    .jingmotingyuan
                    .as_mut()
                    .and_then(|state| state.receipts.take()),
            ]
            .into_iter()
            .flatten()
            .flatten()
        })
        .collect::<Vec<_>>();
    receipts.sort_by_key(|receipt| (receipt.time_us, receipt.actor_index));
    receipts
}

pub(crate) fn initialize(ctx: &mut crate::runtime_api::CallbackContext<'_>) -> Result<(), String> {
    crate::weapons::motor_candy::initialize(ctx)?;
    crate::weapons::bit_game::initialize(ctx)?;
    crate::weapons::whale::initialize(ctx)?;
    crate::weapons::twinbirds::initialize(ctx)?;
    crate::weapons::echoes_on_hold::initialize(ctx)?;
    Ok(())
}

impl RuntimeState {
    pub(crate) fn pause_object_timers(&mut self, from: u64, delta: u64) -> Result<(), String> {
        use crate::simulation::timer_state::future;

        future(&mut self.black_book.arc_active_until_us, from, delta)?;
        future(&mut self.police_rat.arc_active_until_us, from, delta)
    }

    pub(crate) fn pause_world_timers(&mut self, from: u64, delta: u64) -> Result<(), String> {
        use crate::simulation::timer_state::future;

        future(&mut self.be_happy.ready_at_us, from, delta)?;
        future(&mut self.bopu.ready_at_us, from, delta)?;
        future(&mut self.demon_blade.ready_at_us, from, delta)?;
        future(&mut self.knight_candy.ready_at_us, from, delta)?;
        future(&mut self.mind_royale.ready_at_us, from, delta)?;
        future(&mut self.moon.ready_at_us, from, delta)?;
        future(&mut self.noros.ready_at_us, from, delta)?;
        future(&mut self.oraora.ready_at_us, from, delta)?;
        future(&mut self.spider.ready_at_us, from, delta)?;
        future(&mut self.whale.ready_at_us, from, delta)?;
        future(&mut self.bit_game.off_field_ready_at_us, from, delta)?;
        future(&mut self.bit_game.on_field_ready_at_us, from, delta)?;
        future(&mut self.black_book.unsealed_at_us, from, delta)?;
        future(&mut self.rishi.field_until_us, from, delta)?;
        if let Some(deadline) = &mut self.bittercake.next_trigger_us {
            future(deadline, from, delta)?;
        }
        if let Some(proc) = &mut self.nakupeda {
            future(&mut proc.ready_at_us, from, delta)?;
        }
        self.good_boy.pause_world(from, delta)?;
        Ok(())
    }
}
