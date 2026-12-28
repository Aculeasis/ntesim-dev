//! Fractured Psyche and Reforged Self respond to allied casts, including playback.
use super::SKILL;
use crate::runtime_api::CallbackContext;
use crate::simulation::{
    ExactFraction, GameAutonomousEventReceipt, GameCausalTrigger,
    events::{GameEventData, ScheduledGameEvent},
    metadata::{ActionMetadata, ActionPacketMetadata, InputActionRole},
    state::{TargetStatusDeclaration, apply_target_tagged_status},
};
use ntesim_core::buffs::dispatch::{BuffManager, DecayPolicy, RefreshPolicy};
use ntesim_core::execution::CausalPriority;

const FRACTURED: &str = "GE_Player_Nitsa_Blur_1_Damage";
const SINGLE_TARGET: &str = "GE_Player_Nitsa_Level3_Houtai_1_Damage";

pub(crate) fn observe_cast(
    ctx: &mut CallbackContext<'_>,
    caster: usize,
    command_index: usize,
    metadata: &ActionMetadata,
) -> Result<(), String> {
    use InputActionRole::{Qte, RedirectSkill, Ultimate};
    let Some(role @ (RedirectSkill | Qte | Ultimate)) = metadata.input_role else {
        return Ok(());
    };
    if ctx.state.actors[caster].hp == 0 {
        return Ok(());
    }
    for (owner, config) in ctx.request.actors.iter().enumerate() {
        if owner == caster || config.character_id != super::ID || ctx.state.actors[owner].hp == 0 {
            continue;
        }
        if matches!(role, Qte | Ultimate) && config.awakening.has_resonance_6() {
            super::grant_reforged(ctx, owner)?;
        }
        if role == RedirectSkill && metadata.ability_id == crate::characters::haniel::clock::SKILL {
            // Hotori can replay the same command. Each cast arms a fresh observation.
            let state = ctx.state.actors[owner].character.nitsa_mut()?;
            state.pending_throws.remove(&caster);
            if owner != ctx.state.active_actor_index
                && state.emotion > 0
                && state.checkmate.is_none()
            {
                state.pending_throws.insert(caster, command_index);
            }
        } else if matches!(role, RedirectSkill | Qte) {
            respond(ctx, owner, caster, command_index)?;
        }
    }
    Ok(())
}

pub(crate) fn observe_throw_contact(
    ctx: &mut CallbackContext<'_>,
    caster: usize,
    command_index: usize,
    metadata: &ActionPacketMetadata,
) -> Result<(), String> {
    use crate::characters::haniel;
    if metadata.action.ability_id != haniel::clock::SKILL
        || haniel::primary_packet(haniel::clock::SKILL)
            != Some(metadata.packet.damage_effect_id.as_str())
    {
        return Ok(());
    }
    for (owner, config) in ctx.request.actors.iter().enumerate() {
        if config.character_id != super::ID {
            continue;
        }
        let pending = &mut ctx.state.actors[owner]
            .character
            .nitsa_mut()?
            .pending_throws;
        if pending.get(&caster) != Some(&command_index) {
            continue;
        }
        pending.remove(&caster);
        // Finish the throw's same-time recipients before applying Nitsa's A1 debuff.
        ctx.enqueue_content(
            ctx.state.current_time_us,
            CausalPriority::HitDelivery,
            crate::callbacks::ContentEvent::NitsaThrowContact {
                owner,
                caster,
                command_index,
            },
        )?;
    }
    Ok(())
}

pub(crate) fn respond(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    caster: usize,
    command_index: usize,
) -> Result<(), String> {
    if owner == ctx.state.active_actor_index
        || ctx.state.actors[owner].hp == 0
        || ctx.state.actors[caster].hp == 0
        || !super::consume_background(ctx, owner)?
    {
        return Ok(());
    }
    fractured_psyche(ctx, owner, command_index)?;
    // The Psyche bonus precedes this attack. Its new fragment (and A4)
    // follows all recipients of the same cast.
    ctx.enqueue_content(
        ctx.state.current_time_us,
        CausalPriority::ProcCallback,
        crate::callbacks::ContentEvent::NitsaReforged { owner },
    )
}

fn fractured_psyche(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    command_index: usize,
) -> Result<(), String> {
    let config = &ctx.request.actors[owner];
    let key = ctx.state.origins.register(
        ctx.request,
        GameAutonomousEventReceipt {
            actor_index: owner,
            active_actor_index: ctx.state.active_actor_index,
            ability_id: SKILL.into(),
            time_us: ctx.state.current_time_us,
            trigger: GameCausalTrigger::Action { command_index },
            recipient_healing: None,
        },
    )?;
    let coordinate = ctx.state.actors[owner].character.nitsa()?.skill_coordinate;
    let single = config.awakening.has_effect(3) && ctx.state.living_target_count() == 1;
    for effect in std::iter::once(FRACTURED).chain(single.then_some(SINGLE_TARGET)) {
        let (atk_rate, scaling_stat) =
            crate::simulation::inputs::coefficient(ctx.request, config, SKILL, effect, coordinate)?;
        let mut metadata = crate::simulation::metadata::resolve_requested_action_packet(
            &ctx.request.content_id,
            ntesim_data::skill_levels::frozen::tables(),
            super::ID,
            SKILL,
            effect,
            None,
        )?;
        metadata.binding.energy_group_id = Some(crate::runtime_api::next_packet_group(
            owner,
            &mut ctx.state.actors[owner],
        )?);
        let metadata = std::sync::Arc::new(metadata);
        // LockRange_Nitsa_SupSkill inherits BP_PlayerType_LockBoxBase.MaxCount.
        for (target_index, _) in ctx
            .state
            .targets
            .iter()
            .enumerate()
            .filter(|(_, t)| t.hp_current > 0)
            .take(99)
        {
            // BlueBackgroundDamageGE applies the debuff before the main damage.
            if effect == FRACTURED && config.awakening.has_effect(1) {
                reduce_resistance(
                    &mut ctx.state.buffs,
                    owner,
                    target_index,
                    ctx.state.mode_clock.relative_us(),
                    true,
                )?;
            }
            crate::runtime_api::increment_sequence(ctx.sequence)?;
            ctx.queue.push(ScheduledGameEvent {
                time_us: ctx.state.current_time_us,
                priority: CausalPriority::HitDelivery,
                seq: *ctx.sequence,
                data: GameEventData::HitDelivery {
                    command_index: key,
                    actor_index: owner,
                    target_index,
                    ability_id: SKILL.into(),
                    damage_effect_id: effect.into(),
                    atk_rate,
                    scaling_stat,
                    metadata: metadata.clone(),
                },
            });
        }
    }
    Ok(())
}

pub(super) fn reduce_resistance(
    buffs: &mut BuffManager,
    owner: usize,
    target_index: usize,
    now_us: u64,
    psyche: bool,
) -> Result<(), String> {
    let (id, element) = if psyche {
        (
            "nitsa.psyche_resistance",
            "ECharacterElementType::CHARACTER_ELEMENT_TYPE_PSYCHE",
        )
    } else {
        ("nitsa.mental_resistance", "MENTAL")
    };
    apply_target_tagged_status(
        buffs,
        TargetStatusDeclaration {
            source_actor: owner,
            source: super::ID.into(),
            target_index,
            id: id.into(),
            now_us,
            duration_us: 25_000_000,
            reductions: [(element.into(), ExactFraction::new(1, 25)?)].into(),
        },
        Default::default(),
        3,
        RefreshPolicy::Reset,
        DecayPolicy::AllAtOnce,
    )
}
