//! Rate-one follow-up gates for Sakiri's reached montage sections.
use crate::HypothesisId;
use crate::runtime_api::CastContext;
use crate::simulation::{GameScenarioRequest, events::GameEventData, state::ActorRuntime};

const QTE_SWITCH_US: u64 = 1_722_958;
pub(super) const QTE_RECOVERY_US: u64 = 1_778_848;
const BURST_SWITCH_US: u64 = 3_516_703;
pub(crate) const BURST_RELEASE: super::super::cinematics::Release =
    super::super::cinematics::Release::Notify {
        progress_us: 3_533_936,
        montage: "Sagiri_UltralSkill",
    };

#[derive(Clone, Copy, Debug)]
pub(super) struct Window {
    started_us: u64,
    command_index: usize,
    profile: Profile,
}

#[derive(Clone, Copy, Debug)]
struct Profile {
    completion_us: u64,
    any_skill_us: u64,
    next_normal: Option<(u64, u64)>,
    swap_us: Option<u64>,
    redirect_swap_us: Option<u64>,
    model: HypothesisId,
}

impl Profile {
    const fn new(completion_us: u64, any_skill_us: u64, model: HypothesisId) -> Self {
        Self {
            completion_us,
            any_skill_us,
            next_normal: None,
            swap_us: None,
            redirect_swap_us: None,
            model,
        }
    }

    const fn normal(
        completion_us: u64,
        any_skill_us: u64,
        normal_gate_us: u64,
        section_window_end_us: u64,
    ) -> Self {
        Self {
            next_normal: Some((normal_gate_us, section_window_end_us)),
            ..Self::new(
                completion_us,
                any_skill_us,
                super::skill::CHAIN_HYPOTHESIS_ID,
            )
        }
    }
}

// GA_Sagiri_Melee: BP_JumpSection start plus nFrame / 60 under the
// existing section timing convention. TriggerEndAbilityEffect supplies the
// ordinary completion used when an input has no earlier bound gate.
const NORMAL: [Profile; 5] = [
    Profile::normal(977_307, 972_907, 542_377, 976_839),
    Profile::normal(1_110_679, 1_101_246, 749_342, 1_122_470),
    Profile::normal(1_436_939, 999_705, 716_605, 1_021_233),
    Profile::normal(1_250_245, 1_232_204, 707_760, 1_344_063),
    Profile::normal(2_132_256, 1_449_844, 1_433_557, 1_485_424),
];
const LOOP_OPENING: Profile = Profile::normal(983_105, 964_525, 549_715, 1_015_622);

const GROUND_SKILL: Profile = Profile {
    redirect_swap_us: Some(1_320_486),
    ..Profile::new(2_086_268, 1_666_573, super::skill::PACKETS_HYPOTHESIS_ID)
};
const AIR_SKILL: Profile = Profile {
    redirect_swap_us: Some(2_082_660),
    ..Profile::new(2_501_917, 2_082_660, super::skill::PACKETS_HYPOTHESIS_ID)
};
const BURST: Profile = Profile {
    swap_us: Some(BURST_SWITCH_US),
    ..Profile::new(3_627_557, 3_533_663, super::skill::PACKETS_HYPOTHESIS_ID)
};
const QTE: Profile = Profile {
    swap_us: Some(QTE_SWITCH_US),
    ..Profile::new(QTE_RECOVERY_US, 1_776_119, super::support::HYPOTHESIS_ID)
};
pub(super) const RIPOSTE_CONTACT_US: u64 = 499_897;
pub(super) const RIPOSTE_RECOVERY_US: u64 = 1_276_153;
const RIPOSTE: Profile = Profile {
    next_normal: Some((678_049, 1_293_460)),
    ..Profile::new(
        RIPOSTE_RECOVERY_US,
        RIPOSTE_RECOVERY_US,
        super::riposte::HYPOTHESIS_ID,
    )
};

pub(crate) fn skill_swap_deadline(actor: &ActorRuntime) -> Option<u64> {
    let crate::characters::RuntimeState::Sakiri(state) = &actor.character else {
        return None;
    };
    let profile = state.follow_up?.profile;
    actor.locked_until_us.checked_sub(
        profile
            .completion_us
            .saturating_sub(profile.redirect_swap_us?),
    )
}

pub(crate) fn recovery(
    request: &GameScenarioRequest,
    actor: &ActorRuntime,
    ability: &str,
    now: u64,
) -> Option<(u64, HypothesisId)> {
    if !request.uses_source_timing() {
        return None;
    }
    let crate::characters::RuntimeState::Sakiri(state) = &actor.character else {
        return None;
    };
    let action = state.follow_up?;
    if action.started_us != actor.last_action_start_us {
        return None;
    }
    let profile = action.profile;
    let offset = match ability {
        "switch_actor" => profile.swap_us?,
        "GA_Sagiri_Melee" => {
            if let Some((gate, close)) = profile.next_normal {
                let elapsed = now.saturating_sub(action.started_us);
                if elapsed >= close.min(profile.completion_us) {
                    return None;
                }
                gate
            } else {
                profile.any_skill_us
            }
        }
        "GA_Sagiri_Skill" if profile.model == super::riposte::HYPOTHESIS_ID => 0,
        "GA_Sagiri_Skill" | "GA_Sagiri_UltraSkill" => profile.any_skill_us,
        _ => return None,
    };
    action
        .started_us
        .checked_add(offset)
        .map(|deadline| (deadline, profile.model))
}

fn bind(ctx: &mut CastContext<'_>, profile: Profile) -> Result<(), String> {
    if !ctx.request.uses_source_timing() {
        return Ok(());
    }
    ctx.actor.locked_until_us = ctx
        .time_us
        .checked_add(profile.completion_us)
        .ok_or("Sakiri action recovery overflow")?;
    if let Some(swap_us) = profile.swap_us {
        ctx.actor.switch_action_locked_until_us = ctx
            .time_us
            .checked_add(swap_us)
            .ok_or("Sakiri switch gate overflow")?;
    }
    ctx.actor.character.sakiri_mut()?.follow_up = Some(Window {
        started_us: ctx.time_us,
        command_index: ctx.command_index,
        profile,
    });
    Ok(())
}

pub(super) fn normal(
    ctx: &mut CastContext<'_>,
    stage: usize,
    wraps_finisher: bool,
) -> Result<(), String> {
    bind(
        ctx,
        if wraps_finisher {
            LOOP_OPENING
        } else {
            NORMAL[stage]
        },
    )
}

pub(super) fn skill(ctx: &mut CastContext<'_>, airborne: bool) -> Result<(), String> {
    let outgoing = ctx.actor.character.sakiri_mut()?.follow_up;
    bind(ctx, if airborne { AIR_SKILL } else { GROUND_SKILL })?;
    if let Some(action) = outgoing
        && action.profile.model == super::riposte::HYPOTHESIS_ID
    {
        // The voluntary Skill transition may preempt the direct montage damage
        // request. Delivered contacts and unrelated producers keep their owner.
        ctx.queue.retain_raw(|time, event| {
            time <= ctx.time_us
                || !matches!(&event.data, GameEventData::HitDelivery {
                    actor_index, command_index, damage_effect_id, ..
                } if *actor_index == ctx.actor_index
                    && *command_index == action.command_index
                    && damage_effect_id == super::riposte::PACKET)
        });
    }
    Ok(())
}

pub(super) fn riposte(ctx: &mut CastContext<'_>) -> Result<(), String> {
    bind(ctx, RIPOSTE)
}

pub(super) fn burst(ctx: &mut CastContext<'_>) -> Result<(), String> {
    bind(ctx, BURST)
}

pub(super) fn qte(ctx: &mut CastContext<'_>) -> Result<(), String> {
    bind(ctx, QTE)
}

pub(crate) fn clear(actor: &mut ActorRuntime) -> Result<(), String> {
    actor.character.sakiri_mut()?.follow_up = None;
    Ok(())
}

pub(crate) fn normal_stage(state: &super::awakenings::State, now: u64) -> usize {
    if let Some(action) = state.follow_up
        && action.profile.model == super::riposte::HYPOTHESIS_ID
        && now.saturating_sub(action.started_us) < RIPOSTE_RECOVERY_US
    {
        return 3;
    }
    super::super::normal::after_gap(state.normal_stage, state.normal_started_us, now)
}

pub(super) fn wraps_finisher(state: &super::awakenings::State, now: u64) -> bool {
    let Some(action) = state.follow_up else {
        return false;
    };
    let Some((open, close)) = NORMAL[4].next_normal else {
        return false;
    };
    state.normal_stage == 0
        && state.normal_started_us == Some(action.started_us)
        && (open..close).contains(&now.saturating_sub(action.started_us))
}
