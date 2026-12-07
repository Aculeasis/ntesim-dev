//! Owner cancel windows modify recovery admission, never the continuing real clock.
use crate::HypothesisId;
use crate::runtime_api::{CallbackContext, CastContext};
use crate::simulation::{
    GameActionCommand, GameScenarioRequest, PlayerInput, events::GameEventData,
    state::ActorRuntime, timer_queue::EventQueue,
};

pub(crate) const HYPOTHESIS_ID: HypothesisId = HypothesisId::BaicangCancelWindowsV1;

pub(crate) fn commit_input_mode(
    request: &GameScenarioRequest,
    actor: &mut ActorRuntime,
    input: PlayerInput,
) -> Result<(), String> {
    let locked_until_us = actor.locked_until_us;
    let last_action_start_us = actor.last_action_start_us;
    let state = actor.character.baicang_mut()?;
    state.riposte_ready = false;
    if input == PlayerInput::Dash {
        state.normal_stage = 0;
        state.normal_started_us = None;
        state.heavy_dodge_until_us = locked_until_us.saturating_add(2_000_000);
        state.cancel_window = None;
        state.clock.end_action();
        state.derived_skill_stage = 3;
        state.derived_skill_stage_expires_at_us = locked_until_us.saturating_add(2_000_000);
        if super::words::accepted(request)
            || super::riposte::accepted(request)
            || !request.hold_inputs.is_empty()
        {
            state.dodge_immune_until_us = last_action_start_us.saturating_add(350_000);
        }
    }
    Ok(())
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Window {
    pub(super) skill_at_us: Option<u64>,
    pub(super) jump_at_us: Option<u64>,
    pub(super) swap_at_us: Option<u64>,
    pub(super) branch_followup: Option<(u64, u64, usize)>,
    pub(super) command_index: usize,
    pub(super) ability_id: &'static str,
    pub(super) start_us: u64,
    pub(super) hold_us: u64,
    pub(super) emission: EmissionKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EmissionKind {
    Direct,
    Branch1,
    Branch2,
    Skill,
    SkillA,
    SkillB,
    Burst,
    Skia,
    Dodge,
}

impl Window {
    pub(super) fn emitted_at(self, effect: &str, impact: u64) -> Result<u64, String> {
        let offset = match (self.emission, effect) {
            (EmissionKind::Branch1, super::branches::BRANCH1_1_PACKET) => {
                Some(self.hold_us + 486_667)
            }
            (EmissionKind::Branch2, super::branches::BRANCH2_1_PACKET) => {
                return impact
                    .checked_sub(450_000)
                    .ok_or("Baicang missile emission underflow".into());
            }
            (EmissionKind::Skill, _) => Some(18_070),
            (EmissionKind::SkillB, _) => Some(16_652),
            (EmissionKind::Skia, _) => Some(378_030),
            (EmissionKind::SkillA, "GE_Player_Cang_SkillA_Damage1") => Some(216_575),
            _ => None,
        };
        offset.map_or(Ok(impact), |offset| {
            self.start_us
                .checked_add(offset)
                .ok_or("Baicang emission overflow".into())
        })
    }

    pub(super) fn first_skill_emission(self) -> Result<Option<u64>, String> {
        let offset = match self.emission {
            EmissionKind::Skill => Some(18_070),
            EmissionKind::SkillA => Some(216_575),
            EmissionKind::SkillB => Some(16_652),
            _ => None,
        };
        offset
            .map(|offset| {
                self.start_us
                    .checked_add(offset)
                    .ok_or("Baicang Skill emission overflow".into())
            })
            .transpose()
    }
}

pub(crate) fn accepted(request: &GameScenarioRequest) -> bool {
    request
        .model_assumptions
        .get(HYPOTHESIS_ID.as_str())
        .map(String::as_str)
        == Some(HYPOTHESIS_ID.description())
}

pub(crate) fn validate(request: &GameScenarioRequest) -> Result<(), String> {
    super::clock::validate(request)?;
    if accepted(request) && !super::words::accepted(request) {
        return Err("baicang.cancel_windows_v1 requires baicang.power_words_v1".into());
    }
    Ok(())
}

pub(crate) fn capture(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if !accepted(ctx.request)
        && !super::interrupt::accepted(ctx.request)
        && !super::clock::accepted(ctx.request)
    {
        return Ok(());
    }
    let packet_owned = ctx
        .queue
        .iter()
        .filter_map(|event| match &event.data {
            GameEventData::HitDelivery {
                command_index,
                actor_index,
                target_index,
                damage_effect_id,
                ..
            } if *command_index == ctx.command_index
                && *actor_index == ctx.actor_index
                && *target_index == ctx.target_index =>
            {
                Some((event.time_us, event.seq, damage_effect_id.clone()))
            }
            _ => None,
        })
        .min_by_key(|(time, seq, _)| (*time, *seq))
        .map(|(_, _, packet)| packet);
    let packet = packet_owned.as_deref();
    let hold = ctx
        .request
        .hold_inputs
        .get(&ctx.command_index)
        .map_or(0, |input| input.duration_us);
    let causal = super::clock::accepted(ctx.request);
    let (skill, jump) = match packet {
        Some("GE_Player_Cang_Melee1_Damage") => (Some(349_194), Some(223_008)),
        Some("GE_Player_Cang_Melee2_Damage") => (Some(349_490), Some(217_669)),
        Some("GE_Player_Cang_Melee3_Damage") => (Some(417_695), Some(188_398)),
        Some("GE_Player_Cang_Melee4_Damage") => (None, Some(148_623)),
        Some("GE_Player_Cang_Melee5_Damage") => (None, Some(381_923)),
        Some(super::branches::BRANCH1_PACKET) => (None, Some(hold + 436_294)),
        Some(super::branches::BRANCH2_PACKET) => (None, Some(hold + 300_989)),
        Some("GE_Player_Cang_Skill_Damage") => (None, Some(249_464)),
        Some("GE_Player_Cang_SkillA_Damage") => (None, Some(247_532)),
        Some("GE_Player_Cang_SkillB_Damage") => (None, Some(247_532)),
        Some("GE_Player_Cang_UltraSkill2_Damage") => (None, Some(2_871_112)),
        Some(super::riposte::PACKET_ID) => (Some(0), Some(0)),
        Some(super::plunge::PACKET_ID) => {
            let landing = ctx.request.plunge_inputs.get(&ctx.command_index);
            (
                None,
                Some(landing.map_or(0, |input| input.landing_delay_us) + 82_917),
            )
        }
        Some("GE_Player_Cang_QTE_Damage") => (None, Some(1_356_945)),
        Some(super::etd::SKIA_PACKET) => (None, Some(399_466)),
        _ => (None, None),
    };
    let (skill_pause, jump_pause) = match (causal, packet) {
        (false, Some("GE_Player_Cang_Melee1_Damage" | "GE_Player_Cang_Melee2_Damage")) => {
            (29_700, 29_700)
        }
        (false, Some("GE_Player_Cang_Melee3_Damage")) => (60_300, 0),
        (false, Some("GE_Player_Cang_Melee5_Damage")) => (0, 29_700),
        (false, Some(super::branches::BRANCH1_PACKET)) => (0, 70_000),
        (false, Some("GE_Player_Cang_QTE_Damage")) => (0, 210_000),
        _ => (0, 0),
    };
    let swap = match packet {
        Some("GE_Player_Cang_UltraSkill2_Damage") => Some(2_866_837),
        Some("GE_Player_Cang_QTE_Damage") => Some(1_189_169 + jump_pause),
        _ => None,
    };
    let emission = match packet {
        Some(super::branches::BRANCH1_PACKET) => EmissionKind::Branch1,
        Some(super::branches::BRANCH2_PACKET) => EmissionKind::Branch2,
        Some("GE_Player_Cang_Skill_Damage") => EmissionKind::Skill,
        Some("GE_Player_Cang_SkillA_Damage") => EmissionKind::SkillA,
        Some("GE_Player_Cang_SkillB_Damage") => EmissionKind::SkillB,
        Some("GE_Player_Cang_UltraSkill2_Damage") => EmissionKind::Burst,
        Some(super::etd::SKIA_PACKET) => EmissionKind::Skia,
        _ => EmissionKind::Direct,
    };
    let branch_followup = match (
        ctx.request.uses_source_timing() && accepted(ctx.request),
        emission,
    ) {
        // JumpSection starts plus their 12 or 30 frames at 60 fps, then notify end.
        (true, EmissionKind::Branch1) => Some((636_202, 1_361_323, 2)),
        (true, EmissionKind::Branch2) => Some((770_505, 1_380_460, 3)),
        _ => None,
    };
    let ability_id = match ctx.action_metadata.ability_id.as_str() {
        "GA_Cang_Melee" => "GA_Cang_Melee",
        "GA_Cang_Skill" => "GA_Cang_Skill",
        "GA_Cang_UltraSkill" => "GA_Cang_UltraSkill",
        "GA_Cang_QTE" => "GA_Cang_QTE",
        _ => return Err("Baicang cancellation requires a configured native action".into()),
    };
    let deadline = |offset: u64| {
        ctx.time_us
            .checked_add(offset)
            .ok_or("Baicang cancel deadline overflow".to_owned())
    };
    ctx.actor.character.baicang_mut()?.cancel_window = Some(Window {
        command_index: ctx.command_index,
        ability_id,
        start_us: ctx.time_us,
        hold_us: hold,
        emission,
        skill_at_us: skill.map(|time| deadline(time + skill_pause)).transpose()?,
        jump_at_us: jump.map(|time| deadline(time + jump_pause)).transpose()?,
        swap_at_us: swap.map(deadline).transpose()?,
        branch_followup,
    });
    Ok(())
}

pub(crate) fn recovery_override(
    request: &GameScenarioRequest,
    actor: &ActorRuntime,
    ability: &str,
    now: u64,
) -> Option<(u64, HypothesisId)> {
    if !accepted(request) || now > actor.locked_until_us {
        return None;
    }
    let crate::characters::RuntimeState::Baicang(state) = &actor.character else {
        return None;
    };
    let window = state.cancel_window?;
    let project = |deadline| state.clock.gate(window.start_us, deadline);
    let deadline = match ability {
        "jump" => project(window.jump_at_us),
        crate::characters::redirect_swap::INPUT => {
            let progress = match window.emission {
                EmissionKind::Skill => 249_464,
                EmissionKind::SkillA => 247_532,
                EmissionKind::SkillB => 247_532,
                _ => return None,
            };
            project(window.start_us.checked_add(progress))
        }
        "GA_Cang_Skill" => project(window.skill_at_us),
        "switch_actor" => project(window.swap_at_us),
        "GA_Cang_Melee" if request.uses_source_timing() => super::clock::branch_continuation(state)
            .filter(|&(_, end, _)| now < end)
            .map(|(start, _, _)| start)
            .or_else(|| super::clock::normal_gate(actor, state, window)),
        _ => None,
    }?;
    Some((deadline.min(actor.locked_until_us), HYPOTHESIS_ID))
}

pub(super) fn drop_unreleased_direct_hits(
    actor: &ActorRuntime,
    queue: &mut EventQueue,
    actor_index: usize,
    now: u64,
) {
    let crate::characters::RuntimeState::Baicang(state) = &actor.character else {
        return;
    };
    let Some(window) = state.cancel_window else {
        return;
    };
    queue.retain_raw(|time, event| {
        !matches!(
            &event.data,
            GameEventData::HitDelivery {
                actor_index: source,
                command_index,
                ability_id,
                damage_effect_id,
                ..
            } if *source == actor_index
                && *command_index == window.command_index
                && ability_id == window.ability_id
                && matches!(damage_effect_id.as_str(), "GE_Player_Cang_Melee4_Damage" | super::riposte::PACKET_ID)
                && state.clock.emitted_at(event.seq).unwrap_or(time) > now
        )
    });
}

pub(crate) fn on_committed_input(
    ctx: &mut CallbackContext<'_>,
    actor_index: usize,
    command_index: usize,
    input: PlayerInput,
) -> Result<(), String> {
    let now = ctx.state.current_time_us;
    let actor = &mut ctx.state.actors[actor_index];
    if input == PlayerInput::Jump {
        drop_unreleased_direct_hits(actor, ctx.queue, actor_index, now);
        let state = actor.character.baicang_mut()?;
        state.cancel_window = None;
        state.clock.end_action();
        state.normal_stage = 0;
        state.normal_started_us = None;
        state.heavy_dodge_until_us = 0;
        state.riposte_ready = false;
        state.derived_skill_stage_expires_at_us = now.saturating_add(2_000_000);
    }
    if input == PlayerInput::Dash && accepted(ctx.request) {
        let critical = matches!(
            ctx.request.actions.get(command_index),
            Some(GameActionCommand::PlayerInput {
                critical_success: true,
                ..
            })
        );
        let window = Window {
            command_index,
            ability_id: "dash",
            start_us: now,
            hold_us: 0,
            emission: EmissionKind::Dodge,
            skill_at_us: now.checked_add(if critical { 333_141 } else { 0 }),
            jump_at_us: now.checked_add(82_544),
            swap_at_us: None,
            branch_followup: None,
        };
        actor.character.baicang_mut()?.cancel_window = Some(window);
        super::clock::capture_dodge(ctx.request, actor, ctx.queue, actor_index, window)?;
    }
    Ok(())
}
