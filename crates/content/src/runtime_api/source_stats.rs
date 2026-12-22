use super::{BuffStatsView, CallbackContext, ExactFraction, HitModifiers};
use crate::simulation::{
    GameActorConfig, GameScenarioRequest, MISSING_BASE_DEF, state::GameSimulatorState,
};

/// Final source DEF shared by shield snapshot and live overflow mitigation.
pub(crate) fn source_def(
    request: &GameScenarioRequest,
    source: usize,
    buffs: &impl BuffStatsView,
) -> Result<ExactFraction, String> {
    let config = request
        .actors
        .get(source)
        .ok_or("source DEF config missing")?;
    defense_with_gear(
        config,
        buffs,
        crate::gear::source_stats::team_has_three_elements(request)?,
    )?
    .ok_or_else(|| MISSING_BASE_DEF.into())
}

fn defense_with_gear(
    config: &GameActorConfig,
    buffs: &impl BuffStatsView,
    three_elements: bool,
) -> Result<Option<ExactFraction>, String> {
    let Some(defense) = crate::simulation::projected_def(config, buffs)? else {
        return Ok(None);
    };
    let passive = crate::gear::source_stats::def_percent(config, three_elements)?;
    if passive.is_zero() {
        return Ok(Some(defense));
    }
    let Some(base) = config.static_stats.base_def else {
        return Ok(None);
    };
    defense
        .add(ExactFraction::new(base.into(), 1)?.mul(passive)?)
        .map(Some)
}

pub(crate) fn live_def(
    request: &GameScenarioRequest,
    state: &GameSimulatorState,
    source: usize,
    buffs: &impl BuffStatsView,
) -> Result<Option<ExactFraction>, String> {
    let config = request
        .actors
        .get(source)
        .ok_or("source DEF config missing")?;
    let Some(defense) = defense_with_gear(config, buffs, state.team_has_three_elements()?)? else {
        return Ok(None);
    };
    let actor = &state.actors[source];
    let forgotten =
        crate::weapons::forgotten::def_percent(&config.gear_procs, actor, &state.buffs, source)?;
    if forgotten.is_zero() {
        return Ok(Some(defense));
    }
    let Some(base) = config.static_stats.base_def else {
        return Ok(None);
    };
    defense
        .add(ExactFraction::new(base.into(), 1)?.mul(forgotten)?)
        .map(Some)
}

pub(crate) fn team_stats(
    request: &GameScenarioRequest,
    state: &GameSimulatorState,
    target_count: usize,
) -> Result<HitModifiers, String> {
    let mut modifiers = HitModifiers::new(ExactFraction::new(0, 1)?)?;
    crate::characters::team::combat_modifiers(request, state, target_count, None, &mut modifiers)?;
    Ok(modifiers)
}

/// Combine party, owner and equipment effects that need no specific packet.
pub(crate) fn general_modifiers(
    config: &GameActorConfig,
    state: &GameSimulatorState,
    source: usize,
    team: HitModifiers,
) -> Result<HitModifiers, String> {
    let owner = state.inspection_modifiers(config, source, team)?;
    crate::gear::source_stats::inspection_modifiers(config, state, source, owner)
}

pub(crate) fn crit_damage_bonus(
    critical: &super::CriticalContext<'_>,
    buffs: &impl BuffStatsView,
    modifiers: &HitModifiers,
    is_dot: bool,
) -> Result<ExactFraction, String> {
    let bonus = |key| {
        ExactFraction::from_ratio(
            buffs
                .get(key)
                .copied()
                .unwrap_or(crate::formula::Ratio::zero()),
        )
    };
    let mut total = ExactFraction::from_ratio(critical.config.static_stats.crit_damage_bonus)?
        .add(bonus("crit_damage_bonus")?)?
        .add(crate::registry::crit_bonus(critical)?)?;
    if is_dot {
        total = total.add(bonus("crit_damage_bonus_dot")?)?;
    }
    total.add(modifiers.crit_damage_bonus)
}

/// Final source ATK without inventing a packet, recipient or damage category.
pub(crate) fn live_atk(
    request: &GameScenarioRequest,
    state: &GameSimulatorState,
    source: usize,
    buffs: &impl BuffStatsView,
    team: &HitModifiers,
) -> Result<ExactFraction, String> {
    let stat = |key| {
        buffs
            .get(key)
            .copied()
            .map(ExactFraction::from_ratio)
            .unwrap_or_else(|| ExactFraction::new(0, 1))
    };
    let config = request
        .actors
        .get(source)
        .ok_or("source ATK config missing")?;
    let actor = state.actors.get(source).ok_or("source ATK state missing")?;
    let passive = crate::gear::source_stats::atk_percent(
        config,
        actor,
        &state.buffs,
        source,
        state.current_time_us,
        state.team_has_three_elements()?,
    )?;
    let owner = crate::registry::source_atk_percent(
        request,
        config,
        actor,
        state.current_time_us,
        state.mode_clock.relative_us(),
    )?;
    ExactFraction::from_ratio(config.static_stats.atk)?
        .add(
            ExactFraction::new(config.static_stats.base_atk.into(), 1)?.mul(
                stat("atk_percent")?
                    .add(passive)?
                    .add(team.atk_percent)?
                    .add(owner)?,
            )?,
        )?
        .add(stat("atk_add")?)
}

impl CallbackContext<'_> {
    /// Sample the recipient's DEF before incoming damage changes their HP.
    pub(crate) fn live_def(&self, source: usize) -> Result<ExactFraction, String> {
        let buffs = crate::simulation::live_buff_stats(self.state, source, &self.state.buffs)
            .map_err(|e| format!("incoming source DEF query failed: {e:?}"))?;
        live_def(self.request, self.state, source, &buffs.view())?
            .ok_or_else(|| MISSING_BASE_DEF.into())
    }

    pub(crate) fn live_atk(&self, source: usize) -> Result<ExactFraction, String> {
        let buffs = crate::simulation::live_buff_stats(self.state, source, &self.state.buffs)
            .map_err(|e| format!("source ATK modifier query failed: {e:?}"))?;
        live_atk(
            self.request,
            self.state,
            source,
            &buffs.view(),
            &team_stats(self.request, self.state, self.state.living_target_count())?,
        )
    }
}
