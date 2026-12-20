use crate::runtime_api::CastContext;

pub(crate) fn normal_followup(
    actor: &crate::simulation::state::ActorRuntime,
    ability: &str,
    now: u64,
) -> Option<u64> {
    let crate::characters::RuntimeState::Hotori(state) = &actor.character else {
        return None;
    };
    if state.timepiece.mode_active(now) {
        return None;
    }
    let start = state.normal_started_us?;
    if start != actor.last_action_start_us {
        return None;
    }
    let stage = state.normal_stage.checked_sub(1)?;
    let offset = match ability {
        "GA_Jin_Melee" => [298_451, 1_048_201, 765_060, 1_130_530].get(stage)?,
        // These explicit Skill gates follow every known request in their section.
        // Melee2's contacts contribute 39.6 + 9.9 + 9.9 + 14.85 ms of local pause.
        "GA_Jin_Skill" => [396_259 + 59_400, 1_025_954 + 74_250, 850_609].get(stage)?,
        _ => return None,
    };
    start.checked_add(*offset)
}

const SKILL_HITS: &[(&str, u64)] = &[
    ("GE_Player_Jin_Skill3_Damage", 181_953),
    ("GE_Player_Jin_Skill1_Damage", 337_641),
    ("GE_Player_Jin_Skill1_Damage", 410_283),
    ("GE_Player_Jin_Skill3_Damage", 483_224),
    ("GE_Player_Jin_Skill1_Damage", 585_734),
    ("GE_Player_Jin_Skill1_Damage", 670_257),
    ("GE_Player_Jin_Skill2_Damage", 955_666),
];

const BURST_HITS: &[(&str, u64)] = &[
    ("GE_Player_Jin_UltraSkill1_Damage", 2_316_080),
    ("GE_Player_Jin_UltraSkill1_1_Damage", 2_416_466),
    ("GE_Player_Jin_UltraSkill1_2_Damage", 2_516_466),
    ("GE_Player_Jin_UltraSkill1_3_Damage", 2_616_466),
    ("GE_Player_Jin_UltraSkill1_4_Damage", 2_716_466),
    ("GE_Player_Jin_UltraSkill1_5_Damage", 2_816_667),
    ("GE_Player_Jin_UltraSkill2_Damage", 2_900_000),
    ("GE_Player_Jin_UltraSkill4_Damage", 3_927_549),
    ("GE_Player_Jin_UltraSkill3_Damage", 3_971_990),
    ("GE_Player_Jin_UltraSkill3_Damage", 4_002_235),
];

const SKILL_RECOVERY_US: u64 = 1_408_661;
const BURST_RECOVERY_US: u64 = 4_604_238;
// Jin_Skill's Jump notify opens after both Skill.3 pauses and the final Skill.2 pause.
const SKILL_JUMP_US: u64 = 1_001_047 + 46_000 + 46_000 + 100_000;

pub(crate) fn public_skill_timing() -> (u64, u64, u64) {
    (SKILL_RECOVERY_US, 0, SKILL_HITS[0].1)
}

pub(crate) fn public_burst_timing() -> (u64, u64, u64) {
    (BURST_RECOVERY_US, 0, BURST_HITS[0].1)
}

// PlayerJinMelee5_1 and _2 each allow one trigger and disable TriggerOnSpawn.
// Model the first overlap check one period after each independent launch.
const ACTOR_DELAY: u64 = 200_000;

pub(super) fn launched_contact(effect: &str, remaining_us: u64) -> bool {
    matches!(
        effect,
        "GE_Player_Jin_Melee5_Damage" | "GE_Player_Jin_Melee6_Damage"
    ) && remaining_us <= ACTOR_DELAY
}

fn handle_melee(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str())
        != super::primary_packet("GA_Jin_Melee")
    {
        return Err(
            "Hotori normal chain requires the modeled first packet as its admitted input".into(),
        );
    }
    let state = ctx.actor.character.hotori_mut()?;
    state.normal_stage = crate::characters::normal::after_gap(
        state.normal_stage,
        state.normal_started_us,
        ctx.time_us,
    );
    let stage = state.normal_stage;
    state.normal_stage = (stage + 1) % 5;
    state.normal_started_us = Some(ctx.time_us);
    // Rate-one Jin_Melee sections. Include only pauses preceding the marker.
    let contacts: &[(&str, u64)] = match stage {
        0 => &[("GE_Player_Jin_Melee1_Damage", 233_122)],
        1 => &[
            ("GE_Player_Jin_Melee2_Damage", 165_945),
            ("GE_Player_Jin_Melee3_Damage", 465_570 + 39_600),
            ("GE_Player_Jin_Melee3_Damage", 582_251 + 39_600 + 9_900),
            ("GE_Player_Jin_Melee9_Damage", 681_083 + 39_600 + 2 * 9_900),
        ],
        2 => &[
            ("GE_Player_Jin_Melee4_Damage", 216_911),
            ("GE_Player_Jin_Melee4_Damage", 300_769),
            ("GE_Player_Jin_Melee4_Damage", 384_350),
            ("GE_Player_Jin_Melee4_Damage", 465_711),
            ("GE_Player_Jin_Melee4_Damage", 550_963),
        ],
        3 => &[
            ("GE_Player_Jin_Melee5_Damage", 116_667 + ACTOR_DELAY),
            ("GE_Player_Jin_Melee5_Damage", 216_667 + ACTOR_DELAY),
            (
                "GE_Player_Jin_Melee6_Damage",
                569_265 + 2 * 19_800 + ACTOR_DELAY,
            ),
        ],
        4 => &[
            ("GE_Player_Jin_Melee7_Damage", 315_562),
            ("GE_Player_Jin_Melee8_Damage", 566_424 + 30_000),
        ],
        _ => unreachable!(),
    };
    if ctx.request.uses_source_timing() {
        let jump = [
            262_790 + 59_400,
            197_122 + 39_600,
            252_201,
            661_782 + 2 * 19_800,
            339_478 + 30_000,
        ];
        super::timing::set_jump_gate(ctx, jump[stage])?;
    } else if stage == 0 {
        super::timing::set_jump_gate(ctx, 262_790 + 59_400)?;
    }
    if stage != 0 {
        ctx.replace_native_primary_packet(contacts[0].0)?;
    }
    ctx.set_source_contact(contacts[0].1)?;
    ctx.scope_primary_capped_aoe_group(contacts[0].0, super::TARGET_CAP)?;
    for &(effect, offset) in &contacts[1..] {
        ctx.schedule_native_capped_aoe_packet(
            effect,
            ctx.contact_time(offset)?,
            super::TARGET_CAP,
        )?;
    }
    Ok(())
}

fn schedule_train(ctx: &mut CastContext<'_>, hits: &[(&str, u64)]) -> Result<(), String> {
    if ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str())
        != super::primary_packet(ctx.ability_id)
    {
        return Err(
            "Hotori packet train requires the modeled first packet as its admitted primary".into(),
        );
    }
    ctx.cancel_primary_delivery()?;
    for (effect, offset_us) in hits {
        let time_us = ctx
            .time_us
            .checked_add(*offset_us)
            .ok_or("Hotori packet delivery deadline overflow")?;
        ctx.schedule_native_capped_aoe_packet(effect, time_us, super::TARGET_CAP)?;
    }
    Ok(())
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let actor_config = ctx.config;
    let ability_id = ctx.ability_id;

    if actor_config.character_id != "character:1052" {
        return Ok(());
    }

    ctx.actor.character.hotori_mut()?.jump_gate = None;

    if ability_id == "GA_Jin_Melee" {
        if let Some(packet) = ctx
            .packet_metadata
            .map(|packet| packet.damage_effect_id.as_str())
            && super::plunge::is_packet(packet)
        {
            return super::plunge::cast(ctx, packet);
        }
        if ctx
            .packet_metadata
            .is_some_and(|packet| super::katana::is_katana_packet(&packet.damage_effect_id))
        {
            return super::katana::cast(ctx);
        }
        handle_melee(ctx)?;
        return Ok(());
    }

    {
        let state = ctx.actor.character.hotori_mut()?;
        state.normal_stage = 0;
        state.normal_started_us = None;
    }

    match ability_id {
        // Switch-dispatched Support is already scoped by the registry.
        "GA_Jin_QTE"
            if matches!(
                ctx.request.actions.get(ctx.command_index),
                Some(crate::simulation::GameActionCommand::InvokeAbility { .. })
            ) =>
        {
            ctx.scope_primary_capped_aoe_group(
                super::SUPPORT.entry.damage_effect_id,
                super::TARGET_CAP,
            )?;
            Ok(())
        }
        "GA_Jin_Skill" => {
            super::timepiece::commit_skill(ctx)?;
            super::timing::set_jump_gate(ctx, SKILL_JUMP_US)?;
            schedule_train(ctx, SKILL_HITS)
        }
        "GA_Jin_UltraSkill" => {
            super::timepiece::commit_burst(ctx)?;
            // Jin_UltraSkill shares this notify for Jump, AnySkill and Move.
            super::timing::set_jump_gate(ctx, BURST_RECOVERY_US)?;
            schedule_train(ctx, BURST_HITS)
        }
        _ => Ok(()),
    }
}
