pub(crate) mod projection;
use crate::callbacks::ContentEvent;
use crate::runtime_api::{CallbackContext, CastContext, DamageContext, HitModifiers};
use crate::simulation::events::GameEventData;
use crate::simulation::metadata::{DamageElement, InputActionRole, PacketMetadata};
use crate::simulation::{ExactFraction, GameActorConfig, GameEventReceipt, GearProcConfig};
use ntesim_core::buffs::dispatch::{
    BuffDefinition, BuffManager, BuffRecipient, BuffSourceLifetime, BuffStackingScope, DecayPolicy,
    RefreshPolicy,
};
use ntesim_core::execution::CausalPriority;
use ntesim_core::formula::Ratio;
use std::collections::BTreeMap;

pub(crate) const BUFF_OFF_FIELD_BASE_ID: &str = "buff_fork_BitGame_off_field_base";
pub(crate) const BUFF_OFF_FIELD_STACK_ID: &str = "buff_fork_BitGame_off_field_stack";
pub(crate) const BUFF_ON_FIELD_STACK_ID: &str = "buff_fork_BitGame_on_field_psyche_stack";
pub(crate) const SOURCE: &str = "weapon:fork_BitGame";
pub(crate) const ON_FIELD_ICD_US: u64 = 300_000;

pub(crate) fn observe_effects(
    ctx: &mut crate::runtime_api::inspection::EffectInspection<'_>,
    base: Ratio,
    per_stack: Ratio,
) -> Result<(), String> {
    if psyche_active(ctx.actor, ctx.slot == ctx.state.active_actor_index) {
        ctx.add(
            "bit_game.on_field_base",
            BuffRecipient::SelfActor,
            &[("damage_bonus:PSYCHE", ExactFraction::from_ratio(base)?)],
            None,
        )?;
    }
    for buff in ctx.state.buffs.instances() {
        if buff.owner_actor == ctx.slot
            && buff.id == BUFF_ON_FIELD_STACK_ID
            && buff.source == SOURCE
        {
            let total = ExactFraction::from_ratio(per_stack)?
                .mul(ExactFraction::new(buff.stacks.into(), 1)?)?;
            ctx.supplement(
                buff,
                &[("damage_bonus:PSYCHE", total)],
                Some(crate::simulation::GameEffectCondition::BitGameFront),
            )?;
        }
    }
    Ok(())
}
const STACK_DELAY_US: u64 = 100_000;
const CATEGORY_A: &str = "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_A";

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    retained_front: bool,
    pub(crate) off_field_ready_at_us: u64,
    pub(crate) on_field_ready_at_us: u64,
}

pub(crate) fn psyche_active(
    actor: &crate::simulation::state::ActorRuntime,
    on_field: bool,
) -> bool {
    actor.hp > 0 && (on_field || actor.equipment.bit_game.retained_front)
}

fn parameters(config: &GameActorConfig) -> Option<(Ratio, Ratio, u64, Ratio, Ratio)> {
    config.gear_procs.iter().find_map(|proc| match proc {
        GearProcConfig::BitGame {
            off_field_atk_base,
            off_field_atk_per_stack,
            off_field_icd_us,
            on_field_psyche_base,
            on_field_psyche_per_stack,
        } => Some((
            *off_field_atk_base,
            *off_field_atk_per_stack,
            *off_field_icd_us,
            *on_field_psyche_base,
            *on_field_psyche_per_stack,
        )),
        _ => None,
    })
}

pub(crate) fn initialize(ctx: &mut CallbackContext<'_>) -> Result<(), String> {
    for (i, config) in ctx.request.actors.iter().enumerate() {
        let Some((base, ..)) = parameters(config) else {
            continue;
        };
        if i != ctx.state.active_actor_index && ctx.state.actors[i].hp > 0 {
            apply_off_field_base(ctx, i, base)?;
        }
    }
    Ok(())
}

pub(crate) fn on_switch(
    ctx: &mut CallbackContext<'_>,
    previous_actor: usize,
) -> Result<(), String> {
    let incoming = ctx.state.active_actor_index;
    if previous_actor == incoming {
        return Ok(());
    }
    if ctx.state.actors[previous_actor].hp > 0
        && let Some((base, ..)) = parameters(&ctx.request.actors[previous_actor])
    {
        // PlayerChanged keeps both front effects on the departing wearer.
        ctx.state.actors[previous_actor]
            .equipment
            .bit_game
            .retained_front = true;
        apply_off_field_base(ctx, previous_actor, base)?;
    }
    clear_effects(ctx, incoming);
    Ok(())
}

// Re-entry and defeat discard both active effects and pending cue grants.
pub(crate) fn clear_effects(ctx: &mut CallbackContext<'_>, owner: usize) {
    if parameters(&ctx.request.actors[owner]).is_none() {
        return;
    }
    ctx.state.actors[owner].equipment.bit_game.retained_front = false;
    for id in [
        BUFF_ON_FIELD_STACK_ID,
        BUFF_OFF_FIELD_BASE_ID,
        BUFF_OFF_FIELD_STACK_ID,
    ] {
        ctx.state.buffs.remove_owned_buff(id, SOURCE, owner);
    }
    ctx.queue.retain_raw(|_, event| {
        !matches!(
            &event.data,
            GameEventData::Content(ContentEvent::BitGameStack { actor_index, .. })
                if *actor_index == owner
        )
    });
}

fn apply_off_field_base(
    ctx: &mut CallbackContext<'_>,
    wearer_index: usize,
    off_field_atk_base: Ratio,
) -> Result<(), String> {
    let mut stat_modifiers = BTreeMap::new();
    stat_modifiers.insert("atk_percent".into(), off_field_atk_base);
    ctx.state
        .buffs
        .apply_buff(
            BuffDefinition {
                stacking_scope: BuffStackingScope::PerSource,
                semantic_tags: Default::default(),
                source_lifetime: BuffSourceLifetime::WhileAlive,
                id: BUFF_OFF_FIELD_BASE_ID.into(),
                source: SOURCE.into(),
                recipient: BuffRecipient::ActiveActor,
                duration_us: None,
                refresh_policy: RefreshPolicy::Reset,
                max_stacks: 1,
                decay_policy: DecayPolicy::AllAtOnce,
                stat_modifiers,
            },
            wearer_index,
            ctx.state.mode_clock.relative_us(),
        )
        .map_err(|error| format!("buff application failed: {error:?}"))?;
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stack {
    Psyche,
    AllyAtk,
}

pub(crate) fn on_hit(ctx: &mut CastContext<'_>) -> Result<(), String> {
    if parameters(ctx.config).is_none() {
        return Ok(());
    }
    let stack = if ctx.actor_index != ctx.active_actor_index {
        Stack::AllyAtk
    } else {
        let is_basic = ctx
            .packet_metadata
            .and_then(|packet| packet.native_damage_source_category.as_deref())
            .map_or(
                ctx.action_metadata.input_role == Some(InputActionRole::Normal),
                |category| category == CATEGORY_A,
            );
        if !is_basic || !ctx.packet_metadata.is_some_and(is_psyche) {
            return Ok(());
        }
        Stack::Psyche
    };
    // Both gameplay cues decide eligibility at contact and check their ICD after HTDelay.
    ctx.enqueue_content(
        ctx.time_us
            .checked_add(STACK_DELAY_US)
            .ok_or("BitGame stack delay overflow")?,
        CausalPriority::ProcCallback,
        ContentEvent::BitGameStack {
            actor_index: ctx.actor_index,
            stack,
        },
    )
}

pub(crate) fn apply_stack(
    ctx: &mut CallbackContext<'_>,
    owner: usize,
    stack: Stack,
) -> Result<(), String> {
    let now = ctx.state.current_time_us;
    let actor = &mut ctx.state.actors[owner];
    if actor.hp == 0 {
        return Ok(());
    }
    let gear = &mut actor.equipment.bit_game;
    let mut stat_modifiers = BTreeMap::new();
    let (ready, icd, id, recipient, max_stacks, event_kind) = match stack {
        Stack::Psyche => (
            &mut gear.on_field_ready_at_us,
            ON_FIELD_ICD_US,
            BUFF_ON_FIELD_STACK_ID,
            BuffRecipient::SelfActor,
            10,
            "bit_game_on_field_stack",
        ),
        Stack::AllyAtk => {
            let (_, rate, icd, ..) = parameters(&ctx.request.actors[owner])
                .ok_or("BitGame stack requires the wearer's equipment")?;
            stat_modifiers.insert("atk_percent".into(), rate);
            (
                &mut gear.off_field_ready_at_us,
                icd,
                BUFF_OFF_FIELD_STACK_ID,
                BuffRecipient::ActiveActor,
                4,
                "bit_game_off_field_stack",
            )
        }
    };
    if now < *ready {
        return Ok(());
    }
    *ready = now
        .checked_add(icd)
        .ok_or("BitGame ICD deadline overflow")?;
    ctx.state
        .buffs
        .apply_buff(
            BuffDefinition {
                stacking_scope: BuffStackingScope::PerSource,
                semantic_tags: Default::default(),
                source_lifetime: BuffSourceLifetime::WhileAlive,
                id: id.into(),
                source: SOURCE.into(),
                recipient,
                duration_us: None,
                refresh_policy: RefreshPolicy::Reset,
                max_stacks,
                decay_policy: DecayPolicy::AllAtOnce,
                stat_modifiers,
            },
            owner,
            ctx.state.mode_clock.relative_us(),
        )
        .map_err(|error| format!("buff application failed: {error:?}"))?;
    ctx.trace.detail(|| GameEventReceipt {
        time_us: now,
        phase: "ProcCallback".into(),
        event_kind: event_kind.into(),
        active_actor: ctx.state.active_actor_index,
        hit_index: None,
        from_actor: Some(owner),
        to_actor: (stack == Stack::Psyche).then_some(owner),
        energy_change: None,
        energy_fanout: None,
        data: Some(crate::simulation::GameEventPayload {
            stacks: Some(stack_count(&ctx.state.buffs, owner, id)),
            max_stacks: Some(max_stacks),
            ..Default::default()
        }),
    });
    Ok(())
}

fn stack_count(buffs: &BuffManager, owner: usize, id: &str) -> u32 {
    buffs
        .instances()
        .iter()
        .filter(|buff| buff.id == id && buff.source == SOURCE && buff.owner_actor == owner)
        .map(|buff| buff.stacks)
        .sum()
}

fn is_psyche(packet: &PacketMetadata) -> bool {
    packet.element == Some(DamageElement::Psyche)
        || packet.native_damage_type_ex == "EExecutionDamageTypeEX::DAMAGE_TYPE_PSYCHE"
}

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    packet: &PacketMetadata,
    modifiers: HitModifiers,
) -> Result<HitModifiers, String> {
    if !is_psyche(packet) || !psyche_active(ctx.actor, ctx.actor_index == ctx.active_actor_index) {
        return Ok(modifiers);
    }
    let Some((_, _, _, on_field_psyche_base, on_field_psyche_per_stack)) = parameters(ctx.config)
    else {
        return Ok(modifiers);
    };

    modifiers.add_damage(on_field_bonus(
        ctx.buffs,
        ctx.actor_index,
        on_field_psyche_base,
        on_field_psyche_per_stack,
    )?)
}

pub(crate) fn on_field_bonus(
    buffs: &BuffManager,
    owner: usize,
    base: Ratio,
    per_stack: Ratio,
) -> Result<ExactFraction, String> {
    let stacks = stack_count(buffs, owner, BUFF_ON_FIELD_STACK_ID);
    let extra = ExactFraction::from_ratio(per_stack)?.mul(ExactFraction::new(stacks.into(), 1)?)?;
    ExactFraction::from_ratio(base)?.add(extra)
}
