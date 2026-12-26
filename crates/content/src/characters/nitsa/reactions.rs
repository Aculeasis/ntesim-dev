//! Support-triggered Psyche bonuses and Hyperempathy's direct Nova.
use crate::runtime_api::CallbackContext;
use crate::simulation::{
    ExactFraction, GameAutonomousEventReceipt, GameCausalTrigger, GameScenarioRequest,
    NativeScalingStat,
    events::{GameEventData, ScheduledGameEvent},
    metadata::{
        ActionCategory, ActionMetadata, ActionPacketBinding, ActionPacketBindingKind,
        ActionPacketMetadata, InputActionRole, MetadataProvenance, cached_packet_by_id,
    },
    reactions::enhancement::Ledger,
    state::{ActorRuntime, TimedBuffDeclaration, apply_timed_buff},
};
use ntesim_core::buffs::dispatch::{BuffRecipient, BuffStackingScope};
use ntesim_data::reaction_values::ReactionResult;
use std::{collections::BTreeMap, sync::Arc};

pub(crate) const PASSIVE: &str = "GA_Nitsa_Passive_1";
pub(crate) const FRONT: &str = "GE_Player_Nitsa_Passive1_Damage";
pub(crate) const BACK: &str = "GE_Player_Nitsa_Passive1_1_Damage";
const ENTRY_FINAL: &str = "GE_Player_Nitsa_Sup_Skill_3_Damage";

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    pub(crate) nova: Ledger,
    ready_world_us: u64,
}

pub(crate) fn hit_reaction(
    request: &GameScenarioRequest,
    actor: usize,
    runtime: &ActorRuntime,
    effect: &str,
) -> Result<Option<(usize, ReactionResult)>, String> {
    if effect != ENTRY_FINAL || runtime.character.nitsa()?.breakthrough < 4 {
        return Ok(None);
    }
    for (partner, config) in request.actors.iter().enumerate() {
        if actor != partner
            && crate::registry::get_character_descriptor_by_id(&config.character_id)?.element
                == "CHAOS"
        {
            return Ok(Some((partner, ReactionResult::Nova)));
        }
    }
    Ok(None)
}

pub(crate) fn support(
    ctx: &mut CallbackContext<'_>,
    command: usize,
    target: usize,
) -> Result<(), String> {
    let now = ctx.state.mode_clock.relative_us();
    let front = ctx.state.active_actor_index;
    for (owner, config) in ctx.request.actors.iter().enumerate() {
        if config.character_id != super::ID || ctx.state.actors[owner].hp == 0 {
            continue;
        }
        let state = ctx.state.actors[owner].character.nitsa_mut()?;
        if state.breakthrough < 2 || now < state.reactions.ready_world_us {
            continue;
        }
        state.reactions.ready_world_us = now
            .checked_add(18_000_000)
            .ok_or("Nitsa Support cooldown overflow")?;
        // Front and background are separate effect bindings, including when
        // Nitsa occupies both roles. Both stacks precede the first hit.
        for (actor, effect) in [(front, FRONT), (owner, BACK)] {
            if ctx.state.actors[actor].hp == 0 {
                continue;
            }
            let bonus = ExactFraction::new(1, 10)?;
            let mut buff = TimedBuffDeclaration::reset(
                "nitsa.psyche_cycle",
                super::ID,
                BuffRecipient::SpecificActor(actor),
                30_000_000,
                BuffStackingScope::PerSource,
                BTreeMap::from([
                    (
                        "damage_bonus:ECharacterElementType::CHARACTER_ELEMENT_TYPE_PSYCHE".into(),
                        bonus,
                    ),
                    ("mental_damage_bonus".into(), bonus),
                ]),
            );
            buff.max_stacks = 2;
            apply_timed_buff(&mut ctx.state.buffs, buff, owner, now)?;
            schedule_pair(ctx, command, actor, target, effect)?;
        }
    }
    Ok(())
}

fn schedule_pair(
    ctx: &mut CallbackContext<'_>,
    command_index: usize,
    actor_index: usize,
    target_index: usize,
    effect: &str,
) -> Result<(), String> {
    // DT_SkillDamageData supplies no GAName for either effect. The passive
    // owns the action and each recipient supplies their own attack and tags.
    let (mut packet, packet_ga_name) = cached_packet_by_id(
        &ctx.request.content_id,
        ntesim_data::skill_levels::frozen::tables(),
        effect,
    )?;
    if ctx.request.actors[actor_index].character_id == crate::characters::exe::ID {
        packet
            .semantic_tags
            .insert(crate::characters::packet_semantics::SUMMON_DAMAGE_TAG.into());
    }
    let metadata = Arc::new(ActionPacketMetadata {
        action: ActionMetadata::modeled(
            PASSIVE,
            ActionCategory::Skill,
            InputActionRole::Other,
            Vec::new(),
        )
        .into(),
        packet: packet.into(),
        binding: ActionPacketBinding {
            retained_playback: false,
            kind: ActionPacketBindingKind::OwnerChild,
            initiating_ability_id: PASSIVE.into(),
            packet_ga_name,
            provenance: Some(MetadataProvenance::Modeled),
            energy_group_id: None,
        },
    });
    let now = ctx.state.current_time_us;
    let key = ctx.state.origins.register(
        ctx.request,
        GameAutonomousEventReceipt {
            actor_index,
            active_actor_index: ctx.state.active_actor_index,
            ability_id: PASSIVE.into(),
            time_us: now,
            trigger: GameCausalTrigger::Action { command_index },
            recipient_healing: None,
        },
    )?;
    // Each GE ticks immediately and once more before the 150 ms deadline.
    for offset in [0, 100_000] {
        crate::runtime_api::increment_sequence(ctx.sequence)?;
        ctx.queue.push(ScheduledGameEvent {
            time_us: now
                .checked_add(offset)
                .ok_or("Nitsa Support hit overflow")?,
            priority: crate::execution::CausalPriority::HitDelivery,
            seq: *ctx.sequence,
            data: GameEventData::HitDelivery {
                command_index: key,
                actor_index,
                target_index,
                ability_id: PASSIVE.into(),
                damage_effect_id: effect.into(),
                atk_rate: crate::formula::Ratio {
                    numerator: 6,
                    denominator: 1,
                },
                scaling_stat: NativeScalingStat::Atk,
                metadata: metadata.clone(),
            },
        });
    }
    Ok(())
}
