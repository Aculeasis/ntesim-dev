use super::parameters::PARAMETERS;
use crate::runtime_api::{CallbackContext, DamageContext};
use crate::simulation::{ExactFraction, GameEventPayload, GameEventReceipt};
use ntesim_data::reaction_values::ReactionResult;

const ATTENDANCE_DURATION_US: u64 = 15_000_000;
const ATTENDANCE_ATK: ExactFraction = ExactFraction {
    numerator: 3,
    denominator: 20,
};

fn low_hp(target: &crate::simulation::state::TargetRuntime) -> bool {
    (target.hp_current as u128 * PARAMETERS.low_hp_threshold.denominator)
        <= (target.hp_max as u128 * PARAMETERS.low_hp_threshold.numerator)
}

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    mut dmg_bonus: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    let actor_config = ctx.config;
    let ability_id = ctx.ability_id;
    let target = ctx.target;
    // per 1019AwakenEffect1.json / DT_MintEffectFigure.json Mint_Adcance_2_1
    if actor_config.character_id == "character:1019"
        && actor_config.awakening.has_effect(2)
        && ability_id == "GA_Mint019_Skill"
    {
        dmg_bonus = dmg_bonus.add_damage(PARAMETERS.skill_damage_bonus)?;
    }

    // per 1019AwakenEffect1.json / DT_MintEffectFigure.json Mint_Adcance_6_1 (0.40), Mint_Adcance_6_2 (0.15)
    if actor_config.character_id == "character:1019"
        && actor_config.awakening.has_effect(6)
        && low_hp(target)
    {
        dmg_bonus = dmg_bonus.add_damage(PARAMETERS.low_hp_damage_bonus)?;
    }
    Ok(dmg_bonus)
}

/// per 1019AwakenEffect1.json / DT_MintEffectFigure.json Mint_Adcance_4_1 = 0.12.
pub(crate) fn crit_rate_bonus(
    ctx: &crate::runtime_api::CriticalContext<'_>,
) -> Result<ExactFraction, String> {
    if ctx.config.character_id == "character:1019"
        && ctx.config.awakening.has_effect(4)
        && ctx.target_count <= 1
    {
        Ok(PARAMETERS.single_target_crit_rate)
    } else {
        ExactFraction::new(0, 1)
    }
}

pub(crate) fn observe_effects(
    ctx: &mut crate::runtime_api::inspection::EffectInspection<'_>,
) -> Result<(), String> {
    if ctx.config.awakening.has_effect(6) {
        for (index, target) in ctx.state.targets.iter().enumerate() {
            if target.hp_current > 0 && low_hp(target) {
                ctx.against(
                    "mint.a6",
                    index,
                    crate::simulation::GameTargetReason::AtMostFortyPercentHp,
                    ("damage_bonus", PARAMETERS.low_hp_damage_bonus),
                    None,
                    None,
                )?;
            }
        }
    }
    ctx.add(
        "mint.a4_single_target",
        ntesim_core::buffs::dispatch::BuffRecipient::SelfActor,
        &[("crit_rate_bonus", crit_rate_bonus(&ctx.critical())?)],
        None,
    )
}

pub(crate) fn apply_a3_attendance_bonus(
    buffs: &mut ntesim_core::buffs::dispatch::BuffManager,
    actor_index: usize,
    now_us: u64,
) -> Result<(), String> {
    crate::simulation::state::apply_timed_buff(
        buffs,
        crate::simulation::state::TimedBuffDeclaration::reset(
            "mint.a3_attendance_bonus",
            "character:1019",
            ntesim_core::buffs::dispatch::BuffRecipient::SelfActor,
            ATTENDANCE_DURATION_US,
            ntesim_core::buffs::dispatch::BuffStackingScope::PerSource,
            std::collections::BTreeMap::from([("atk_percent".into(), ATTENDANCE_ATK)]),
        ),
        actor_index,
        now_us,
    )
    .map_err(|error| format!("Mint A3 buff application failed: {error}"))
}

pub(crate) fn on_reaction(
    ctx: &mut CallbackContext<'_>,
    reaction: ReactionResult,
) -> Result<(), String> {
    if !matches!(reaction, ReactionResult::Blossom | ReactionResult::Hexed) {
        return Ok(());
    }
    for (actor, config) in ctx.request.actors.iter().enumerate() {
        if config.character_id != "character:1019"
            || !config.awakening.has_effect(3)
            || ctx.state.actors[actor].hp == 0
        {
            continue;
        }
        apply_a3_attendance_bonus(
            &mut ctx.state.buffs,
            actor,
            ctx.state.mode_clock.relative_us(),
        )?;
        ctx.trace.detail(|| GameEventReceipt {
            time_us: ctx.state.current_time_us,
            phase: "ReactionOrBreak".into(),
            event_kind: "mint_a3_attendance_bonus_applied".into(),
            active_actor: ctx.state.active_actor_index,
            hit_index: None,
            from_actor: Some(actor),
            to_actor: Some(actor),
            energy_change: None,
            energy_fanout: None,
            data: Some(GameEventPayload {
                reaction: Some(reaction.key().into()),
                atk_percent: Some(ATTENDANCE_ATK),
                duration_us: Some(ATTENDANCE_DURATION_US),
                ..Default::default()
            }),
        });
    }
    Ok(())
}
