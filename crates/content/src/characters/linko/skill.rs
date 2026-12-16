use super::awakenings::State;
use super::parameters::PARAMETERS;
use crate::runtime_api::{ActorHitContext, CallbackContext, CastContext};
use crate::simulation::events::{GameEventData, ScheduledGameEvent};
use crate::simulation::metadata::DamageElement;
use crate::simulation::state::{TargetStatusDeclaration, apply_target_status};
use crate::simulation::{ExactFraction, GameActionCommand, GameScenarioRequest};
use ntesim_core::buffs::dispatch::BuffRecipient;
use ntesim_core::execution::CausalPriority;
use std::collections::BTreeMap;

pub(crate) const SKILL: &str = "GA_Radio072_Skill";
pub(crate) const BURST: &str = "GA_Radio072_UltraSkill";
pub(crate) const FINISHER: &str = "GE_Player_Radio072_UltraSkill3_Damage";
pub(crate) const FINISHER_A2: &str = "GE_Player_Radio072_UltraSkill3_Damage_level2";
pub(crate) const BURST_WAVE: &str = "GE_Player_Radio072_UltraSkill2_Damage";
pub(crate) const FIELD_PULSE: &str = "GE_Player_Radio072_UltralSkillLTE_AOE_Damage";
pub(crate) const FIELD_PULSE_A4: &str = "GE_Player_Radio072_UltralSkillLTE_AOE_Level4_Damage";
pub(crate) const SYNC_TAG: &str = "linko_synced_strike";
pub(super) const NORMAL: &str = "GA_Radio072_Melee";
const RIPOSTE: &str = "GA_Radio072_PerfectEvade";
pub(crate) const RIPOSTE_PACKET: &str = "GE_Player_Radio072_PerfectEvadeAttack_Damage";
pub(crate) const RIPOSTE_FINISH: &str = "GE_Player_Radio072_PerfectEvadeAttack_1_Damage";
pub(crate) const PLUNGE: &str = "GE_Player_Radio072_AirAttack_Damage";
const BRANCH: &str = "GE_Player_Radio072_Branch_Damage";
const SKILL_ROCKETS: [(&str, u64); 4] = [
    ("GE_Player_Radio072_Skill1_Damage", 130_542),
    ("GE_Player_Radio072_Skill2_Damage", 281_632),
    ("GE_Player_Radio072_Skill3_Damage", 488_676),
    ("GE_Player_Radio072_Skill4_Damage", 783_425),
];
pub(crate) const BURST_OPEN_US: u64 = 2_800_000;
const BURST_START_US: u64 = 243_112;
pub(crate) const ALLY_STRIKE_RELEASE_US: u64 = 1_002_216;
pub(crate) const BURST_RECOVERY_US: u64 = 2_602_380;
pub(super) const BURST_RELEASE_US: u64 = 2_566_559;
const ALLY_STRIKE_IMPACT_US: u64 = 817_401;
const SKILL_XIAOZHEN_RELEASE_US: u64 = 1_782_790;
const SKILL_ALLY_RECOVERY_US: u64 = 1_044_023;
const SKILL_XIAOZHEN_RECOVERY_US: u64 = 1_884_081;
pub(super) const SKILL_SELECTION_US: u64 = SKILL_ROCKETS[3].1;
const BURST_WAVES_US: [u64; 6] = [
    1_528_235, 1_657_431, 1_768_642, 1_879_167, 1_990_050, 2_107_317,
];
const BURST_FINISH_US: u64 = 2_354_017;

pub(crate) fn timing(action: &str) -> Option<(u64, u64, u64)> {
    match action {
        "skill" => Some((
            SKILL_SELECTION_US + SKILL_XIAOZHEN_RECOVERY_US,
            12_000_000,
            SKILL_ROCKETS[0].1,
        )),
        "burst" => Some((
            BURST_OPEN_US + BURST_RECOVERY_US,
            20_000_000,
            BURST_START_US,
        )),
        _ => None,
    }
}

pub(crate) fn validate_inputs(request: &GameScenarioRequest) -> Result<(), String> {
    for (&index, selections) in &request.linko_sync_inputs {
        let Some(GameActionCommand::InvokeAbility {
            actor_index,
            ability_id,
            ..
        }) = request.actions.get(index)
        else {
            return Err("linko_sync_inputs must identify a Linko Skill or Burst.".into());
        };
        let valid_count = match ability_id.as_str() {
            SKILL => selections.len() == 1,
            BURST => selections.len() <= 3 && selections.iter().all(Option::is_some),
            _ => false,
        };
        let mut unique = std::collections::BTreeSet::new();
        if request
            .actors
            .get(*actor_index)
            .is_none_or(|actor| actor.character_id != "character:1072")
            || !valid_count
            || selections.iter().any(|&selected| {
                !unique.insert(selected)
                    || selected
                        .is_some_and(|ally| ally == *actor_index || ally >= request.actors.len())
            })
        {
            return Err(format!(
                "Invalid Linko sync selections for command {index}."
            ));
        }
    }
    Ok(())
}

pub(crate) fn oversync_remaining_us(state: &State, now: u64) -> u64 {
    state.oversync_until_us.unwrap_or(0).saturating_sub(now)
}

pub(crate) fn on_defeat(actor: &mut crate::simulation::state::ActorRuntime) {
    if let crate::characters::RuntimeState::Linko(state) = &mut actor.character {
        let generation = state.pulse_generation.wrapping_add(1);
        *state = State::default();
        state.pulse_generation = generation;
    }
}

fn handle_melee(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx
        .packet_metadata
        .is_none_or(|packet| packet.damage_effect_id != "GE_Player_Radio072_Melee1_Damage")
    {
        return Err("Linko Normal requires the chain's first packet.".into());
    }
    let held = ctx
        .request
        .hold_inputs
        .get(&ctx.command_index)
        .filter(|input| input.duration_us > 0);
    if let Some(input) = held {
        let delay = input
            .duration_us
            .checked_add(384_212)
            .ok_or("Linko held Normal impact overflow")?;
        let recovery = input
            .duration_us
            .checked_add(717_194)
            .ok_or("Linko held Normal recovery overflow")?;
        ctx.actor.character.reset_normal_chain();
        super::timing::bind(ctx, super::timing::Kind::Branch(input.duration_us))?;
        ctx.set_primary_timing(delay, recovery)?;
        ctx.replace_native_primary_packet(BRANCH)?;
        return ctx
            .scope_primary_capped_aoe_group(BRANCH, super::BOX_CAP)
            .map(|_| ());
    }
    let state = ctx.actor.character.linko_mut()?;
    let stage = crate::characters::normal::after_gap(
        state.normal_stage,
        state.normal_started_us,
        ctx.time_us,
    );
    state.normal_stage = (stage + 1) % 5;
    state.normal_started_us = Some(ctx.time_us);
    let (primary, impact, ready, children): (&str, u64, u64, &[(&str, u64)]) = match stage {
        0 => ("GE_Player_Radio072_Melee1_Damage", 200_848, 383_665, &[]),
        1 => (
            "GE_Player_Radio072_Melee2_Damage",
            136_292,
            934_875,
            &[("GE_Player_Radio072_Melee2_Damage", 280_211)],
        ),
        2 => ("GE_Player_Radio072_Melee3_Damage", 132_992, 416_504, &[]),
        3 => (
            "GE_Player_Radio072_Melee4_1_Damage",
            166_175,
            if ctx.request.uses_source_timing() {
                super::timing::NORMAL_FOUR_COMBO_US
            } else {
                1_497_751
            },
            &[
                ("GE_Player_Radio072_Melee4_2_Damage", 366_884),
                ("GE_Player_Radio072_Melee4_3_Damage", 649_419),
                ("GE_Player_Radio072_Melee4_3_Damage", 731_232),
                ("GE_Player_Radio072_Melee4_3_Damage", 801_199),
                ("GE_Player_Radio072_Melee4_3_Damage", 884_733),
                ("GE_Player_Radio072_Melee4_3_Damage", 966_784),
                ("GE_Player_Radio072_Melee4_Damage", 1_383_177),
            ],
        ),
        4 => ("GE_Player_Radio072_Melee5_Damage", 567_171, 754_457, &[]),
        _ => unreachable!(),
    };
    super::timing::bind(ctx, super::timing::Kind::Normal(stage))?;
    ctx.set_primary_timing(impact, ready)?;
    if stage != 0 {
        ctx.replace_native_primary_packet(primary)?;
    }
    ctx.scope_primary_capped_aoe_group(primary, super::BOX_CAP)?;
    for &(packet, delay) in children {
        ctx.schedule_native_capped_aoe_packet(packet, ctx.time_us + delay, super::BOX_CAP)?;
    }
    Ok(())
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    super::timing::retire(ctx.actor, ctx.queue, ctx.actor_index)?;
    let packet = ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str());
    if ctx.ability_id == NORMAL && !matches!(packet, Some(RIPOSTE_PACKET | PLUNGE)) {
        let state = ctx.actor.character.linko_mut()?;
        state.riposte_ready = false;
        state.airborne = false;
        return handle_melee(ctx);
    }
    let state = ctx.actor.character.linko_mut()?;
    state.normal_stage = 0;
    state.normal_started_us = None;
    state.riposte_ready = false;
    state.airborne = false;
    if packet == Some(PLUNGE) {
        return cast_plunge(ctx);
    }
    if packet == Some(RIPOSTE_PACKET) {
        return cast_riposte(ctx);
    }
    match ctx.ability_id {
        SKILL => cast_skill(ctx),
        BURST => cast_burst(ctx),
        "GA_Radio072_QTE" => {
            // A qualified switch has already expanded the shared Support packet.
            if !matches!(
                ctx.request.actions.get(ctx.command_index),
                Some(GameActionCommand::SwitchActor { .. })
            ) {
                ctx.scope_primary_capped_aoe_group(
                    super::SUPPORT.entry.damage_effect_id,
                    super::BOX_CAP,
                )?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

fn cast_skill(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx
        .packet_metadata
        .is_none_or(|packet| packet.damage_effect_id != SKILL_ROCKETS[0].0)
    {
        return Err("Linko Skill requires its first barrage packet.".into());
    }
    let selected = ctx
        .request
        .linko_sync_inputs
        .get(&ctx.command_index)
        .map(|options| options[0])
        .unwrap_or_else(|| (0..ctx.request.actors.len()).find(|&ally| ally != ctx.actor_index));
    let ready = skill_recovery(selected.filter(|&ally| ctx.team_hp_snapshot[ally].current > 0));
    if !ctx
        .queue
        .cast_id(ctx.actor_index, ctx.command_index)
        .playback
    {
        super::timing::bind(ctx, super::timing::Kind::Barrage)?;
    }
    ctx.set_primary_timing(SKILL_ROCKETS[0].1, SKILL_SELECTION_US + ready)?;
    ctx.scope_primary_capped_aoe_group(SKILL_ROCKETS[0].0, super::BOX_CAP)?;
    for (packet, delay) in SKILL_ROCKETS.into_iter().skip(1) {
        ctx.schedule_native_capped_aoe_packet(packet, ctx.time_us + delay, super::BOX_CAP)?;
    }
    schedule_sync(ctx, selected, true, ctx.time_us + SKILL_ROCKETS[3].1)
}

fn cast_burst(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let candidates = 0..ctx.request.actors.len();
    let default = candidates
        .filter(|&ally| ally != ctx.actor_index)
        .take(3)
        .map(Some);
    let selected: Vec<_> = match ctx.request.linko_sync_inputs.get(&ctx.command_index) {
        Some(selections) => selections.clone(),
        None => default.collect(),
    };
    let living: Vec<_> = selected
        .into_iter()
        .flatten()
        .filter(|&ally| ctx.team_hp_snapshot[ally].current > 0)
        .collect();
    let selection_end = BURST_OPEN_US + living.len() as u64 * ALLY_STRIKE_RELEASE_US;
    super::timing::bind(ctx, super::timing::Kind::Burst(selection_end))?;
    ctx.set_primary_timing(BURST_START_US, selection_end + BURST_RECOVERY_US)?;
    ctx.cancel_primary_delivery()?;
    let duration = super::buff_duration(&ctx.config.awakening, BURST).unwrap();
    let array_index = ctx.native_array_index.ok_or("Linko Burst talent missing")?;
    let owner = ctx.actor.character.linko_mut()?;
    owner.oversync_until_us = Some(ctx.world_time_us + duration);
    owner.field_talent = array_index;
    owner.last_field_support.clear();
    if ctx.config.awakening.has_effect(3) {
        ctx.actor.ability_cooldowns.remove(SKILL);
    }
    if ctx.config.awakening.has_resonance_6() {
        let bonus = PARAMETERS.resonance_field_damage_bonus;
        ctx.refresh_buff(
            "linko.resonance_field",
            BuffRecipient::TeamAll,
            duration,
            BTreeMap::from([
                (
                    "damage_bonus:ECharacterElementType::CHARACTER_ELEMENT_TYPE_NATURE".into(),
                    bonus,
                ),
                (
                    "damage_bonus:ECharacterElementType::CHARACTER_ELEMENT_TYPE_INCANTATION".into(),
                    bonus,
                ),
            ]),
        )?;
    }
    for (index, selected) in living.into_iter().enumerate() {
        let start = BURST_OPEN_US + index as u64 * ALLY_STRIKE_RELEASE_US;
        schedule_sync(ctx, Some(selected), false, ctx.time_us + start)?;
    }
    for delay in BURST_WAVES_US {
        ctx.schedule_native_capped_aoe_packet(
            BURST_WAVE,
            ctx.time_us + selection_end + delay,
            super::BOX_CAP,
        )?;
    }
    let finisher = if ctx.config.awakening.has_effect(2) {
        FINISHER_A2
    } else {
        FINISHER
    };
    ctx.schedule_native_capped_aoe_packet(
        finisher,
        ctx.time_us + selection_end + BURST_FINISH_US,
        super::BOX_CAP,
    )?;
    Ok(())
}

fn cast_plunge(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let flight = ctx
        .request
        .plunge_inputs
        .get(&ctx.command_index)
        .ok_or("Linko plunge requires declared airtime and height")?;
    let impact = flight
        .landing_delay_us
        .checked_add(66_214)
        .ok_or("Linko plunge impact overflow")?;
    let recovery = flight
        .landing_delay_us
        .checked_add(247_857)
        .ok_or("Linko plunge recovery overflow")?;
    let factor = ExactFraction::new(1, 1)?.add(ExactFraction::from_ratio(flight.height_bonus)?)?;
    ctx.set_primary_timing(impact, recovery)?;
    ctx.scale_primary_coefficient(PLUNGE, factor)?;
    ctx.scope_primary_capped_aoe_group(PLUNGE, super::BOX_CAP)
        .map(|_| ())
}

pub(crate) fn validate_plunge(
    ctx: &crate::runtime_api::PlungeInputContext<'_>,
) -> Result<(), String> {
    if ctx.metadata.action.ability_id != NORMAL || ctx.metadata.packet.damage_effect_id != PLUNGE {
        return Err("Linko plunge requires its native Normal landing packet".into());
    }
    ctx.validate_recovery(247_857, "Linko plunge deadline overflow")
}

pub(crate) fn riposte_binding(effect: &str) -> Option<&'static str> {
    matches!(effect, RIPOSTE_PACKET | RIPOSTE_FINISH).then_some(RIPOSTE)
}

fn cast_riposte(ctx: &mut CastContext<'_>) -> Result<(), String> {
    super::timing::bind(ctx, super::timing::Kind::Riposte)?;
    ctx.set_primary_timing(165_839, 1_333_560)?;
    ctx.cancel_primary_delivery()?;
    for delay in [165_839, 254_858, 500_775] {
        ctx.schedule_native_capped_aoe_packet(RIPOSTE_PACKET, ctx.time_us + delay, super::BOX_CAP)?;
    }
    ctx.schedule_native_capped_aoe_packet(RIPOSTE_FINISH, ctx.time_us + 1_100_274, super::BOX_CAP)?;
    Ok(())
}

fn schedule_sync(
    ctx: &mut CastContext<'_>,
    selected: Option<usize>,
    from_skill: bool,
    at: u64,
) -> Result<(), String> {
    crate::runtime_api::increment_sequence(ctx.sequence)?;
    ctx.queue.push(ScheduledGameEvent {
        time_us: at,
        priority: CausalPriority::ProcCallback,
        seq: *ctx.sequence,
        data: GameEventData::Content(crate::callbacks::ContentEvent::LinkoSync {
            actor_index: ctx.actor_index,
            command_index: ctx.command_index,
            target_index: ctx.target_index,
            selected,
            from_skill,
        }),
    });
    Ok(())
}

fn skill_recovery(selected: Option<usize>) -> u64 {
    if selected.is_some() {
        SKILL_ALLY_RECOVERY_US
    } else {
        SKILL_XIAOZHEN_RECOVERY_US
    }
}

fn skill_release(selected: Option<usize>) -> u64 {
    if selected.is_some() {
        ALLY_STRIKE_RELEASE_US
    } else {
        SKILL_XIAOZHEN_RELEASE_US
    }
}

pub(crate) fn on_sync(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    command: usize,
    target: usize,
    selected: Option<usize>,
    from_skill: bool,
) -> Result<(), String> {
    if ctx.state.actors[owner].hp == 0 {
        return Ok(());
    }
    let available_teammates = ctx
        .state
        .actors
        .iter()
        .enumerate()
        .filter(|&(ally, actor)| ally != owner && actor.hp > 0)
        .count();
    let selected = if from_skill {
        selected.filter(|&ally| ctx.state.actors[ally].hp > 0)
    } else {
        selected
    };
    // Selection during playback spends live Modulation, but has no player
    // recovery or cinematic of its own inside World's Tide.
    let real_selection = from_skill && !ctx.queue.cast_id(owner, command).playback;
    if real_selection {
        let release = ctx.state.current_time_us + skill_release(selected);
        ctx.state.actors[owner].character.linko_mut()?.action = None;
        ctx.state.actors[owner].locked_until_us =
            ctx.state.current_time_us + skill_recovery(selected);
        crate::simulation::pause::start_finite_cinematic(
            ctx.state,
            ctx.queue,
            ctx.sequence,
            ntesim_core::kernel::timing::PauseOwner {
                owner,
                generation: command as u64,
            },
            release,
            if selected.is_none() {
                "Xiaozhen: char_radio_skill_skill1_2_Montage Common.EndAbilitySkill".into()
            } else {
                "Ally Synced Strike: modeled from Linko's QTE Common.EndAbilitySkill".into()
            },
        )?;
    }
    if from_skill {
        let state = ctx.state.actors[owner].character.linko_mut()?;
        state.skill_partner = selected;
        let empty = if selected.is_none() {
            3usize.saturating_sub(available_teammates)
        } else {
            0
        };
        let points = state.spend_modulation()?;
        let mut bonus = ExactFraction::new(6 + empty as u128, 4)?
            .add(points.mul(ExactFraction::new(1, 250)?)?)?;
        if ctx.request.actors[owner].awakening.has_effect(5)
            && selected
                .map(|ally| super::synced::skill_reaction(ctx.request, ally))
                .transpose()?
                .flatten()
                .is_none()
        {
            bonus = bonus.add(ExactFraction::new(1, 2)?)?;
        }
        state.skill_sync_damage = Some(bonus);
    }
    // If the barrage defeats the aimed target, only a borrowed ally strike
    // loses its target. Xiaozhen's throw can still hit surviving dummies.
    if ctx.state.targets[target].hp_current == 0
        && (selected.is_some() || !ctx.state.targets.iter().any(|target| target.hp_current > 0))
    {
        return Ok(());
    }
    let element = selected
        .map(|ally| super::synced::ally_element(ctx.request, ally))
        .transpose()?
        .unwrap_or(DamageElement::Nature);
    let origin = super::synced::strike(
        ctx,
        owner,
        command,
        target,
        element,
        selected.is_none(),
        ALLY_STRIKE_IMPACT_US,
    )?;
    if real_selection && selected.is_none() {
        super::timing::bind_xiaozhen(ctx, owner, origin)?;
    }
    let state = ctx.state.actors[owner].character.linko_mut()?;
    if from_skill {
        state.skill_sync_command = Some(origin);
    }
    state.charged_partner = selected.map(|ally| (origin, ally));
    Ok(())
}

pub(crate) fn on_hit(ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
    if ctx.applied_hp_loss == 0 || ctx.actor_index != ctx.active_actor_index {
        return Ok(());
    }
    super::timing::contact(ctx)?;
    // Sync frequency is measured in ten-thousandths of a point.
    let amount = match ctx.damage_effect_id {
        "GE_Player_Radio072_Melee1_Damage" => 36_399,
        "GE_Player_Radio072_Melee2_Damage" => 12_485,
        "GE_Player_Radio072_Melee3_Damage" => 29_670,
        "GE_Player_Radio072_Melee4_1_Damage" => 9_788,
        "GE_Player_Radio072_Melee4_2_Damage" => 21_886,
        "GE_Player_Radio072_Melee4_3_Damage" => 10_187,
        "GE_Player_Radio072_Melee4_Damage" => 25_250,
        "GE_Player_Radio072_Melee5_Damage" => 54_330,
        RIPOSTE_PACKET | RIPOSTE_FINISH => 40_000,
        _ => return Ok(()),
    };
    let state = ctx.actor.character.linko_mut()?;
    let contact = (ctx.command_index, ctx.time_us);
    if state.modulation_contact != Some(contact) {
        state.modulation_contact = Some(contact);
        state.gain_modulation(ExactFraction::new(amount, 10_000)?)?;
    }
    Ok(())
}

pub(super) fn tune(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    target: usize,
    element: &DamageElement,
) -> Result<(), String> {
    if !super::awakenings::passive_unlocked(&ctx.request.actors[owner], 4) {
        return Ok(());
    }
    let Some(element) = element.actor_element_name() else {
        return Ok(());
    };
    apply_target_status(
        &mut ctx.state.buffs,
        TargetStatusDeclaration {
            source_actor: owner,
            source: "linko.precision_tuning".into(),
            target_index: target,
            id: format!("linko.precision_tuning.{element}"),
            now_us: ctx.state.mode_clock.relative_us(),
            duration_us: 12_000_000,
            reductions: BTreeMap::from([
                (element.into(), ExactFraction::new(8, 100)?),
                (
                    format!("ECharacterElementType::CHARACTER_ELEMENT_TYPE_{element}"),
                    ExactFraction::new(8, 100)?,
                ),
            ]),
        },
    )
}

pub(crate) fn validate_hold(
    ctx: &crate::runtime_api::HeldAbilityContext<'_>,
) -> Result<(), String> {
    let crate::runtime_api::HeldAbilityContext {
        request,
        command: index,
        input,
        ability_id,
        damage_effect_id,
        ..
    } = *ctx;
    if ability_id != NORMAL
        || damage_effect_id != "GE_Player_Radio072_Melee1_Damage"
        || input.moving
        || request.plunge_inputs.contains_key(&index)
    {
        return Err(format!(
            "Linko hold at command {index} requires a stationary Normal."
        ));
    }
    Ok(())
}
