use crate::HypothesisId;
mod config;
pub(crate) use config::{validate_config, validate_deadline};
pub(crate) mod projection;
use crate::runtime_api::{CastContext, DamageContext, HitModifiers};
use crate::simulation::metadata::{InputActionRole, PacketMetadata};
use crate::simulation::state::TimedBuffDeclaration;
use crate::simulation::{ExactFraction, GameScenarioRequest, GearProcConfig};
use ntesim_core::buffs::dispatch::{BuffRecipient, BuffStackingScope};

pub(crate) const HYPOTHESIS_ID: HypothesisId = HypothesisId::WeaponsMarchingBeyondTimeV1;
const MAX_STACKS: u32 = 3;
const SOURCE: &str = "weapon:fork_Time";
const CRIT_BUFF: &str = "marching_beyond_time.ultimate_crit";
const DEF_IGNORE_BUFF: &str = "marching_beyond_time.def_ignore";
const CRIT_STAT: &str = "ultimate_crit_damage_bonus";
const DEF_IGNORE_STAT: &str = "ultimate_def_ignore";
const ULTIMATE_CATEGORY: &str = "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_Q";

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) wastelab_active: bool,
    pub(crate) stacks: u32,
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx
        .config
        .gear_procs
        .iter()
        .any(|p| matches!(p, GearProcConfig::MarchingBeyondTime { .. }))
    {
        ctx.record_hypothesis(HYPOTHESIS_ID)?;
    }
    Ok(())
}

pub(crate) fn observe_team_admission(
    request: &GameScenarioRequest,
    state: &mut crate::simulation::state::GameSimulatorState,
    actor_index: usize,
    role: Option<InputActionRole>,
) -> Result<(), String> {
    for (wearer_index, config) in request.actors.iter().enumerate() {
        let Some(GearProcConfig::MarchingBeyondTime {
            state_crit_damage_bonus,
            crit_damage_per_stack,
            def_ignore,
            def_ignore_duration_us,
            ..
        }) = config
            .gear_procs
            .iter()
            .find(|p| matches!(p, GearProcConfig::MarchingBeyondTime { .. }))
        else {
            continue;
        };
        let runtime = &mut state.actors[wearer_index].equipment.marching_beyond_time;
        if actor_index == wearer_index {
            match role {
                Some(InputActionRole::RedirectSkill) => {
                    runtime.wastelab_active = true;
                    runtime.stacks = 0;
                    state
                        .buffs
                        .remove_owned_buff(CRIT_BUFF, SOURCE, wearer_index);
                    state
                        .buffs
                        .remove_owned_buff(DEF_IGNORE_BUFF, SOURCE, wearer_index);
                }
                Some(InputActionRole::Ultimate) if runtime.wastelab_active => {
                    let stacks = runtime.stacks;
                    runtime.wastelab_active = false;
                    runtime.stacks = 0;
                    let bonus = ExactFraction::from_ratio(*state_crit_damage_bonus)?.add(
                        ExactFraction::from_ratio(*crit_damage_per_stack)?
                            .mul(ExactFraction::new(stacks.into(), 1)?)?,
                    )?;
                    state.apply_buff(
                        wearer_index,
                        TimedBuffDeclaration::reset(
                            CRIT_BUFF,
                            SOURCE,
                            BuffRecipient::SelfActor,
                            *def_ignore_duration_us,
                            BuffStackingScope::PerSource,
                            std::collections::BTreeMap::from([(CRIT_STAT.into(), bonus)]),
                        ),
                    )?;
                    if stacks == MAX_STACKS {
                        state.apply_buff(
                            wearer_index,
                            TimedBuffDeclaration::reset(
                                DEF_IGNORE_BUFF,
                                SOURCE,
                                BuffRecipient::SelfActor,
                                *def_ignore_duration_us,
                                BuffStackingScope::PerSource,
                                std::collections::BTreeMap::from([(
                                    DEF_IGNORE_STAT.into(),
                                    ExactFraction::from_ratio(*def_ignore)?,
                                )]),
                            ),
                        )?;
                    }
                }
                _ => {}
            }
        } else if runtime.wastelab_active
            && matches!(
                role,
                Some(InputActionRole::RedirectSkill | InputActionRole::Qte)
            )
        {
            runtime.stacks = (runtime.stacks + 1).min(MAX_STACKS);
        }
    }
    Ok(())
}

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    packet: &PacketMetadata,
    mut modifiers: HitModifiers,
) -> Result<HitModifiers, String> {
    // Both native effects require State.Damage.UltraSkill. The frozen damage
    // table exposes category Q, with Hotori's tagged Time Stop plunge in A.
    let ultimate_damage = packet.semantic_tags.contains("State.Damage.UltraSkill")
        || packet.native_damage_source_category.as_deref() == Some(ULTIMATE_CATEGORY)
        || packet.damage_effect_id == crate::characters::hotori::plunge::TIME_STOP;
    if ultimate_damage {
        if let Some(bonus) = ctx.buff_stats.get(CRIT_STAT) {
            modifiers = modifiers.add_crit_damage(ExactFraction::from_ratio(*bonus)?)?;
        }
        if let Some(ignore) = ctx.buff_stats.get(DEF_IGNORE_STAT) {
            modifiers.defense_ignore = modifiers
                .defense_ignore
                .add(ExactFraction::from_ratio(*ignore)?)?;
        }
    }
    Ok(modifiers)
}
