use super::events::Event;
use super::parameters::PARAMETERS;
use super::passive;
use super::timing::{Action, Montage};
use crate::callbacks::ContentEvent;
use crate::runtime_api::{ActorHitContext, CallbackContext, CastContext};
use crate::simulation::events::{GameEventData, ScheduledGameEvent};
use crate::simulation::{ExactFraction, GameEventPayload, GameEventReceipt};
use ntesim_core::execution::CausalPriority;

const JUDGMENT_SPAWN: u64 = 166_667;
const COMBO_SPAWN: u64 = 333_332;
const VERDICT_SPAWN: u64 = 3_449_909;

pub(crate) fn interrupt(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    event_index: usize,
) -> Result<crate::simulation::GameActorInterruptReceipt, String> {
    let actor = &ctx.state.actors[owner];
    let progress = ctx
        .state
        .current_time_us
        .saturating_sub(actor.last_action_start_us);
    let combo = matches!(
        actor.character.shinku()?.action,
        Some(Action {
            montage: Montage::Judgment { combo: true },
            ..
        })
    );
    let receipt =
        ctx.interrupt_source_cast(
            owner,
            event_index,
            "GA_Shinku_Skill",
            |effect, _| match effect {
                "GE_Player_Shinku_UltraSkillPre_Rage_Damage" => {
                    progress >= if combo { COMBO_SPAWN } else { JUDGMENT_SPAWN }
                }
                "GE_Player_Shinku_UltraSkill_Rage_Damage" => progress >= VERDICT_SPAWN,
                _ => false,
            },
        );
    if let Some(command) = receipt.interrupted_command_index {
        let state = ctx.state.actors[owner].character.shinku_mut()?;
        state.action = None;
        state.normal_stage = 0;
        state.normal_started_us = None;
        if matches!(&ctx.request.actions[command], crate::simulation::GameActionCommand::InvokeAbility { damage_effect_id, .. } if damage_effect_id == "GE_Player_Shinku_UltraSkill_Rage_Damage")
        {
            end_verdict_rage(ctx, owner)?;
        }
    }
    Ok(receipt)
}

pub(crate) fn is_burst_followup(effect_id: &str) -> bool {
    matches!(
        effect_id,
        "GE_Player_Shinku_UltraSkillPre_Rage_Damage" | "GE_Player_Shinku_UltraSkill_Rage_Damage"
    )
}

fn handle_melee(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str())
        == super::primary_packet("GA_Shinku_Melee")
    {
        let montage = Montage::normal(ctx.actor.character.shinku()?, ctx.time_us);
        let Montage::Normal {
            stage,
            rage: in_rage,
            pre,
        } = montage
        else {
            unreachable!();
        };
        {
            let state = ctx.actor.character.shinku_mut()?;
            state.normal_stage = (stage + 1) % 5;
            state.normal_started_us = Some(ctx.time_us);
            state.action = ctx.request.uses_source_timing().then_some(Action {
                start: ctx.time_us,
                montage,
            });
        }
        let contacts: &[(&str, u64)] = match (in_rage, stage) {
            (false, 0) => &[(
                "GE_Player_Shinku_Melee1_1_Damage",
                if pre { 166_714 } else { 166_664 },
            )],
            (false, 1) => &[
                ("GE_Player_Shinku_Melee1_2_Damage", 133_382),
                ("GE_Player_Shinku_Melee1_2_1_Damage", 325_191),
            ],
            (false, 2) => &[
                ("GE_Player_Shinku_Melee1_3_Damage", 66_709),
                ("GE_Player_Shinku_Melee1_3_1_Damage", 216_778),
                ("GE_Player_Shinku_Melee1_3_2_Damage", 383_616),
                ("GE_Player_Shinku_Melee1_3_3_Damage", 733_336),
            ],
            (false, 3) => &[
                ("GE_Player_Shinku_Melee1_4_Damage", 333_354),
                ("GE_Player_Shinku_Melee1_4_1_Damage", 633_399),
            ],
            (false, 4) => &[("GE_Player_Shinku_Melee1_5_Damage", 216_758)],
            (true, 0) if pre => &[
                ("GE_Player_Shinku_Melee1_Rage_Damage", 183_327),
                ("GE_Player_Shinku_Melee1_1_Rage_Damage", 283_502),
            ],
            (true, 0) => &[
                ("GE_Player_Shinku_Melee1_Rage_Damage", 133_142),
                ("GE_Player_Shinku_Melee1_1_Rage_Damage", 233_317),
            ],
            (true, 1) => &[("GE_Player_Shinku_Melee2_Rage_Damage", 257_852)],
            (true, 2) => &[
                ("GE_Player_Shinku_Melee3_Rage_Damage", 83_460),
                ("GE_Player_Shinku_Melee3_1_Rage_Damage", 375_584),
                ("GE_Player_Shinku_Melee3_1_Rage_Damage", 474_674),
                ("GE_Player_Shinku_Melee3_1_Rage_Damage", 575_128),
                ("GE_Player_Shinku_Melee3_1_Rage_Damage", 766_586),
                ("GE_Player_Shinku_Melee3_1_Rage_Damage", 899_877),
            ],
            (true, 3) => &[
                ("GE_Player_Shinku_Melee4_Rage_Damage", 33_251),
                ("GE_Player_Shinku_Melee4_1_Rage_Damage", 449_764),
            ],
            (true, 4) => &[("GE_Player_Shinku_Melee5_Rage_Damage", 633_334)],
            _ => unreachable!(),
        };
        if in_rage || stage != 0 {
            ctx.replace_native_primary_packet(contacts[0].0)?;
        }
        ctx.schedule_aimed_train(contacts, 1)?;
    } else {
        let state = ctx.actor.character.shinku_mut()?;
        state.normal_stage = 0;
        state.normal_started_us = None;
        state.action = None;
    }
    Ok(())
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let actor_config = ctx.config;
    let ability_id = ctx.ability_id;

    if actor_config.character_id != "character:1076" {
        return Ok(());
    }

    if ability_id == "GA_Shinku_Melee" {
        handle_melee(ctx)?;
    } else {
        let state = ctx.actor.character.shinku_mut()?;
        state.normal_stage = 0;
        state.normal_started_us = None;
        state.action = None;
    }

    if matches!(
        ability_id,
        "GA_Shinku_Melee" | "GA_Shinku_Skill" | "GA_Shinku_UltraSkill" | "GA_Shinku_QTE"
    ) {
        passive::on_attack_cast(ctx)?;
    }

    super::SUPPORT.scope_explicit_cast(ctx)?;
    match ability_id {
        "GA_Shinku_Skill" => cast_skill(ctx),
        "GA_Shinku_UltraSkill" => cast_burst(ctx),
        _ => Ok(()),
    }
}

// Ordinary Skill does not activate Surging Crimson.
fn cast_skill(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let packet_id = ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str());
    let rage = packet_id == Some("GE_Player_Shinku_Skill1_Rage_Damage");
    if rage {
        let second_strike = ctx.schedule_aimed_train(
            &[
                ("GE_Player_Shinku_Skill1_Rage_Damage", 99_742),
                ("GE_Player_Shinku_Skill2_Rage_Damage", 666_714),
            ],
            super::parameters::BOX_TARGET_CAP,
        )?;
        // Playback repeats the strikes and A5 heal after the stance has ended.
        // Only a real Scarlet Descent spends its gauge and earns a Judgment.
        if !ctx.is_playback() {
            let fading_cost = ExactFraction::new(PARAMETERS.fading_reason_max.into(), 1)?;
            let shinku = ctx.actor.character.shinku_mut()?;
            if let Some(pool) = &mut shinku.fading_reason {
                pool.spend_up_to(fading_cost)?;
            }
            shinku.scarlet_descent_casts += 1;
            if shinku.scarlet_descent_casts <= 3 {
                shinku.crimson_judgment_stacks += 1;
            }
        }

        if ctx.config.awakening.has_effect(5) {
            crate::runtime_api::increment_sequence(ctx.sequence)?;
            ctx.queue.push(ScheduledGameEvent {
                time_us: second_strike,
                priority: CausalPriority::ProcCallback,
                seq: *ctx.sequence,
                data: GameEventData::Content(ContentEvent::Shinku(Event::ScarletDescentHeal {
                    owner: ctx.actor_index,
                    command: ctx.command_index,
                })),
            });
        }
    } else if packet_id == Some("GE_Player_Shinku_Skill1_1_Damage") {
        ctx.schedule_aimed_train(
            &[
                ("GE_Player_Shinku_Skill1_1_Damage", 150_017),
                ("GE_Player_Shinku_Skill1_2_Damage", 349_985),
                ("GE_Player_Shinku_Skill1_3_Damage", 741_938),
            ],
            super::parameters::BOX_TARGET_CAP,
        )?;
    } else {
        return Err(
            "Shinku ordinary Skill train requires the modeled first packet as its admitted primary"
                .into(),
        );
    }
    if ctx.request.uses_source_timing() {
        ctx.actor.character.shinku_mut()?.action = Some(Action {
            start: ctx.time_us,
            montage: Montage::Skill { rage },
        });
    }
    Ok(())
}

fn cast_burst(ctx: &mut CastContext<'_>) -> Result<(), String> {
    let ability_id = ctx.ability_id;
    let packet_id = ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str());
    if packet_id == Some("GE_Player_Shinku_UltraSkillPre_Rage_Damage") {
        let is_judgment_dash = ctx
            .actor
            .character
            .shinku()
            .map(|s| {
                s.surging_crimson_until_us > ctx.time_us
                    && ctx.time_us >= s.followup_unlock_us()
                    && s.crimson_judgment_stacks > 0
            })
            .unwrap_or(false);
        if is_judgment_dash {
            let spawn = if ctx.actor.character.shinku()?.crimson_judgment_combo {
                COMBO_SPAWN
            } else {
                JUDGMENT_SPAWN
            };
            let contacts = [0, 60_000, 120_000, 180_000]
                .map(|offset| ("GE_Player_Shinku_UltraSkillPre_Rage_Damage", spawn + offset));
            ctx.schedule_aimed_train(&contacts, super::parameters::BOX_TARGET_CAP)?;
            let shinku = ctx.actor.character.shinku_mut()?;
            shinku.crimson_judgment_stacks = shinku.crimson_judgment_stacks.saturating_sub(1);
            if ctx.request.uses_source_timing() {
                shinku.action = Some(Action {
                    start: ctx.time_us,
                    montage: Montage::Judgment {
                        combo: shinku.crimson_judgment_combo,
                    },
                });
            }
            shinku.crimson_judgment_combo = true;
        }
    } else if packet_id == Some("GE_Player_Shinku_UltraSkill_Rage_Damage") {
        let is_verdict = ctx
            .actor
            .character
            .shinku()
            .map(|s| {
                s.surging_crimson_until_us > ctx.time_us
                    && ctx.time_us >= s.followup_unlock_us()
                    && s.crimson_judgment_stacks == 0
            })
            .unwrap_or(false);
        if is_verdict {
            let mut contacts = std::array::from_fn::<_, 11, _>(|i| {
                (
                    "GE_Player_Shinku_UltraSkill_Rage_Damage",
                    VERDICT_SPAWN + 100_000 * i as u64,
                )
            });
            contacts[10] = ("GE_Player_Shinku_UltraSkill2_Rage_Damage", 4_449_964);
            let finisher =
                ctx.schedule_aimed_train(&contacts, super::parameters::BOX_TARGET_CAP)?;
            // Client GA_Shinku_UltraSkill_Rage.EndAbilityRemoveGEs clears Surging Crimson
            // after Verdict's hits settle, rather than before damage evaluation.
            crate::runtime_api::increment_sequence(ctx.sequence)?;
            ctx.queue.push(ScheduledGameEvent {
                time_us: finisher,
                priority: CausalPriority::ProcCallback,
                seq: *ctx.sequence,
                data: GameEventData::Content(ContentEvent::Shinku(Event::EndVerdictRage {
                    owner: ctx.actor_index,
                    command: ctx.command_index,
                })),
            });
        }
    } else {
        if packet_id != super::primary_packet(ability_id) {
            return Err(
                "Shinku Burst train requires the modeled first packet as its admitted primary"
                    .into(),
            );
        }
        // The source descriptor precedes aim resolution. Bind recovery to the same
        // target that selects the cinematic when the command commits.
        let boss_entry = ctx.request.targets[ctx.target_index].is_boss;
        let recovery_us = if boss_entry {
            PARAMETERS.burst_boss_recovery_us
        } else {
            PARAMETERS.burst_default_recovery_us
        };
        if ctx.request.uses_source_timing() {
            ctx.actor.locked_until_us = ctx
                .time_us
                .checked_add(recovery_us)
                .ok_or("Shinku Burst recovery overflow")?;
        }
        // Both the ordinary .3 and Boss .8 events use UltraSkill3 damage.
        let contacts: &[(&str, u64)] = if boss_entry {
            &[
                ("GE_Player_Shinku_UltraSkill1_Damage", 3_283_237),
                ("GE_Player_Shinku_UltraSkill3_Damage", 3_716_582),
                ("GE_Player_Shinku_UltraSkill3_Damage", 3_949_925),
                ("GE_Player_Shinku_UltraSkill3_Damage", 4_183_704),
                ("GE_Player_Shinku_UltraSkill3_Damage", 4_466_812),
                ("GE_Player_Shinku_UltraSkill3_Damage", 4_716_606),
                ("GE_Player_Shinku_UltraSkill7_Damage", 5_449_993),
            ]
        } else {
            &[
                ("GE_Player_Shinku_UltraSkill1_Damage", 3_283_237),
                ("GE_Player_Shinku_UltraSkill2_Damage", 3_933_178),
                ("GE_Player_Shinku_UltraSkill3_Damage", 4_433_120),
                ("GE_Player_Shinku_UltraSkill3_Damage", 4_683_348),
                ("GE_Player_Shinku_UltraSkill3_Damage", 4_899_828),
                ("GE_Player_Shinku_UltraSkill3_Damage", 5_183_731),
                ("GE_Player_Shinku_UltraSkill3_Damage", 5_416_639),
                ("GE_Player_Shinku_UltraSkill4_Damage", 6_199_454),
                ("GE_Player_Shinku_UltraSkill5_Damage", 6_433_279),
            ]
        };
        ctx.schedule_aimed_train(contacts, super::parameters::BOX_TARGET_CAP)?;
        let fading_max = ExactFraction::new(PARAMETERS.fading_reason_max.into(), 1)?;
        let shinku = ctx.actor.character.shinku_mut()?;
        if let Some(pool) = &mut shinku.fading_reason {
            pool.spend_up_to(fading_max)?;
        }
        shinku.surging_crimson_until_us = ctx
            .time_us
            .checked_add(PARAMETERS.rage_duration_us)
            .ok_or("Shinku surging_crimson deadline overflow")?;
        shinku.scarlet_descent_casts = 0;
        shinku.crimson_judgment_stacks = 0;
        shinku.crimson_judgment_combo = false;
        ctx.actor.ability_cooldowns.remove("GA_Shinku_Skill");
        if ctx.config.awakening.has_effect(5) {
            passive::apply_a5_def_buff(
                ctx.buffs,
                ctx.actor_index,
                ctx.world_time_us,
                PARAMETERS.rage_duration_us,
            )?;
        }
    }

    Ok(())
}

pub(crate) fn end_verdict_rage(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
    if ctx.state.actors[owner].hp == 0 {
        return Ok(());
    }
    passive::remove_a5_def_buff(&mut ctx.state.buffs, owner);
    let shinku = ctx.state.actors[owner].character.shinku_mut()?;
    shinku.surging_crimson_until_us = 0;
    shinku.crimson_judgment_stacks = 0;
    shinku.scarlet_descent_casts = 0;
    if let Some(pool) = &mut shinku.fading_reason {
        let max = ExactFraction::new(PARAMETERS.fading_reason_max.into(), 1)?;
        pool.spend_up_to(max)?;
    }
    Ok(())
}

pub(crate) fn apply_a5_heal(ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
    if ctx.state.actors[owner].hp == 0 {
        return Ok(());
    }
    let base_atk = ctx.request.actors[owner].static_stats.base_atk;
    let base_heal = ExactFraction::new(
        u128::from(base_atk) * u128::from(PARAMETERS.a5_heal_atk_multiplier),
        1,
    )?;
    let settlement = ctx.settle_healing(owner, owner, base_heal)?;
    ctx.trace.detail(|| GameEventReceipt {
        time_us: ctx.state.current_time_us,
        phase: "ProcCallback".into(),
        event_kind: "shinku_a5_scarlet_descent_heal".into(),
        active_actor: ctx.state.active_actor_index,
        hit_index: None,
        from_actor: Some(owner),
        to_actor: Some(owner),
        energy_change: None,
        energy_fanout: None,
        data: Some(GameEventPayload {
            gross: Some(settlement.gross),
            ..Default::default()
        }),
    });
    Ok(())
}

pub(super) fn is_rage_melee(effect_id: &str) -> bool {
    matches!(
        effect_id,
        "GE_Player_Shinku_Melee1_Rage_Damage"
            | "GE_Player_Shinku_Melee1_1_Rage_Damage"
            | "GE_Player_Shinku_Melee2_Rage_Damage"
            | "GE_Player_Shinku_Melee3_Rage_Damage"
            | "GE_Player_Shinku_Melee3_1_Rage_Damage"
            | "GE_Player_Shinku_Melee4_Rage_Damage"
            | "GE_Player_Shinku_Melee4_1_Rage_Damage"
            | "GE_Player_Shinku_Melee5_Rage_Damage"
    )
}

fn hit_resource_gain(
    effect_id: &str,
    in_rage: bool,
    resource_multiplier: u32,
    content_id: &str,
) -> Result<Option<ExactFraction>, String> {
    let scale = match effect_id {
        // Watch captures the consumed stacks. Lone Stride uses the unscaled
        // ChargeAdd of its own AoE, separately from the team reaction grant.
        "GE_Player_Shinku_Watch_Damage" | "GE_Player_Shinku_ReactionAOE_Damage" => {
            ExactFraction::new(resource_multiplier.into(), 1)?
        }
        "GE_Player_Shinku_QTE_Damage" if !in_rage => ExactFraction::new(1, 1)?,
        _ if in_rage && is_rage_melee(effect_id) => {
            // 13 Fading Reason per full Tidal Assault from 12.998 total ChargeAdd.
            ExactFraction::new(6500, 6499)?
        }
        "GE_Player_Shinku_Melee1_1_Damage"
        | "GE_Player_Shinku_Melee1_2_Damage"
        | "GE_Player_Shinku_Melee1_2_1_Damage"
        | "GE_Player_Shinku_Melee1_3_Damage"
        | "GE_Player_Shinku_Melee1_3_1_Damage"
        | "GE_Player_Shinku_Melee1_3_2_Damage"
        | "GE_Player_Shinku_Melee1_3_3_Damage"
        | "GE_Player_Shinku_Melee1_4_Damage"
        | "GE_Player_Shinku_Melee1_4_1_Damage"
        | "GE_Player_Shinku_Melee1_5_Damage"
            if !in_rage =>
        {
            // 18 Defiant Spirit per full ordinary chain from 17.6 total ChargeAdd.
            ExactFraction::new(45, 44)?
        }
        "GE_Player_Shinku_Skill1_1_Damage"
        | "GE_Player_Shinku_Skill1_2_Damage"
        | "GE_Player_Shinku_Skill1_3_Damage"
            if !in_rage =>
        {
            // 5 Defiant Spirit per Skill from 5.2 total ChargeAdd.
            ExactFraction::new(25, 26)?
        }
        _ => return Ok(None),
    };
    let scalar = ntesim_data::native_damage::charge_add(
        content_id,
        ntesim_data::skill_levels::frozen::tables(),
        effect_id,
    )?
    .ok_or_else(|| format!("Shinku hit {effect_id} missing ChargeAdd"))?;
    let native_charge = crate::simulation::native_fraction(scalar);
    Ok(Some(native_charge.mul(scale)?))
}

fn grant_gauges_on_hit(ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
    // Ungrouped Skill copies follow the aimed-packet rule used by Cycle and teammate energy.
    if ctx.applied_hp_loss == 0
        || (ctx.packet_group_id.is_none()
            && ctx.target_index != ctx.request.aim_target(ctx.command_index))
    {
        return Ok(());
    }
    let in_rage = ctx.actor.character.shinku()?.surging_crimson_until_us > ctx.time_us;
    let Some(amount) = hit_resource_gain(
        ctx.damage_effect_id,
        in_rage,
        ctx.resource_multiplier,
        &ctx.request.content_id,
    )?
    else {
        return Ok(());
    };
    if amount.is_zero() {
        return Ok(());
    }
    if let Some(group) = ctx.packet_group_id
        && !ctx
            .actor
            .character
            .shinku_mut()?
            .granted_resource_groups
            .insert(group.to_owned())
    {
        return Ok(());
    }
    if in_rage {
        let state = ctx.actor.character.shinku_mut()?;
        let pool = state
            .fading_reason
            .as_mut()
            .ok_or("Shinku Fading Reason pool missing")?;
        let (applied, _) = pool.grant(amount)?;
        if !applied.is_zero() {
            ctx.trace.detail(|| GameEventReceipt {
                time_us: ctx.time_us,
                phase: "HitDelivery".into(),
                event_kind: "shinku_fading_reason_grant".into(),
                active_actor: ctx.active_actor_index,
                hit_index: Some(ctx.hit_index),
                from_actor: Some(ctx.actor_index),
                to_actor: Some(ctx.actor_index),
                energy_change: None,
                energy_fanout: None,
                data: Some(GameEventPayload {
                    reason: Some(format!("{}/{}", applied.numerator, applied.denominator)),
                    ..Default::default()
                }),
            });
        }
    } else {
        let snapshot = crate::simulation::energy::EnergySnapshot::capture(ctx.actor);
        ctx.actor.grant_unscaled_fractional_energy(amount)?;
        let receipt = snapshot.receipt(
            ctx.actor,
            crate::simulation::GameEnergySource::ShinkuHit,
            ctx.actor_index,
            ctx.actor_index,
            Some(amount),
        )?;
        ctx.trace.push(GameEventReceipt {
            time_us: ctx.time_us,
            phase: "HitDelivery".into(),
            event_kind: "shinku_ordinary_hit_energy_grant".into(),
            active_actor: ctx.active_actor_index,
            hit_index: Some(ctx.hit_index),
            from_actor: Some(ctx.actor_index),
            to_actor: Some(ctx.actor_index),
            energy_change: Some(receipt),
            energy_fanout: None,
            data: None,
        });
    }
    Ok(())
}

pub(crate) fn on_hit(ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
    if ctx.config.character_id != "character:1076" {
        return Ok(());
    }
    if ctx.config.awakening.has_effect(2)
        && super::awakenings::is_ultra_packet(ctx.damage_effect_id)
    {
        let reductions = std::collections::BTreeMap::from([(
            "ECharacterElementType::CHARACTER_ELEMENT_TYPE_COSMOS".into(),
            PARAMETERS.a2_cosmos_resistance_reduction,
        )]);
        ctx.refresh_status(
            "shinku.pre_dawn",
            PARAMETERS.a2_resistance_duration_us,
            reductions,
        )?;
    }
    grant_gauges_on_hit(ctx)?;
    passive::try_trigger_watch_hits(ctx)?;
    Ok(())
}
