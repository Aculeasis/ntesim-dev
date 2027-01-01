use crate::runtime_api::{CastContext, DamageContext, HitModifiers};
use crate::simulation::metadata::{DamageElement, InputActionRole, PacketMetadata};
use crate::simulation::state::TimedBuffDeclaration;
use crate::simulation::{ExactFraction, GearProcConfig};
use ntesim_core::buffs::dispatch::{BuffDuration, BuffManager, BuffRecipient};
use std::collections::BTreeMap;

const BUFF_ID: &str = "kite.redirect_skill_atk_up";
const SOURCE: &str = "weapon:fork_Kite";

fn window(
    buffs: &BuffManager,
    actor_index: usize,
    now_us: u64,
) -> Option<&ntesim_core::buffs::dispatch::ActiveBuffInstance> {
    buffs.instances().iter().find(|buff| {
        buff.id == BUFF_ID
            && buff.source == SOURCE
            && buff.owner_actor == actor_index
            && buff.recipient == BuffRecipient::SelfActor
            && matches!(
                buff.duration,
                BuffDuration::Timed { expires_at_us, .. } if expires_at_us > now_us
            )
    })
}

pub(crate) fn on_cast(ctx: &mut CastContext<'_>) -> Result<(), String> {
    for proc in &ctx.config.gear_procs {
        let GearProcConfig::KiteAtk {
            atk_bonus,
            duration_us,
            ..
        } = proc
        else {
            continue;
        };
        if ctx.action_metadata.input_role != Some(InputActionRole::RedirectSkill) {
            continue;
        }
        let bonus = ExactFraction::from_ratio(*atk_bonus)?;
        crate::simulation::state::apply_timed_buff(
            ctx.buffs,
            TimedBuffDeclaration::nonrefreshing(
                BUFF_ID,
                SOURCE,
                BuffRecipient::SelfActor,
                *duration_us,
                BTreeMap::from([("atk_percent".into(), bonus)]),
            ),
            ctx.actor_index,
            ctx.world_time_us,
        )
        .map_err(|error| format!("Watch Your Heads! buff grant failed: {error}"))?;
    }
    Ok(())
}

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    packet: &PacketMetadata,
    mut modifiers: HitModifiers,
) -> Result<HitModifiers, String> {
    for proc in &ctx.config.gear_procs {
        let GearProcConfig::KiteAtk { lakshana_bonus, .. } = proc else {
            continue;
        };
        if packet.element != Some(DamageElement::Lakshana) {
            continue;
        }
        if window(ctx.buffs, ctx.actor_index, ctx.world_time_us).is_none() {
            continue;
        }
        for tag in [
            crate::simulation::reactions::REMORA_STATUS_TAG,
            crate::simulation::reactions::STAIN_STATUS_TAG,
        ] {
            if crate::simulation::state::target_tagged_status_stacks(
                ctx.buffs,
                ctx.target_index,
                tag,
                ctx.world_time_us,
            )? > 0
            {
                modifiers = modifiers.add_damage(ExactFraction::from_ratio(*lakshana_bonus)?)?;
                break;
            }
        }
    }
    Ok(modifiers)
}

pub(crate) fn observe_effects(
    ctx: &mut crate::runtime_api::inspection::EffectInspection<'_>,
    bonus: crate::formula::Ratio,
) -> Result<(), String> {
    use crate::runtime_api::inspection::buff_deadline;
    use crate::simulation::{
        GameTargetReason,
        reactions::{REMORA_STATUS_TAG, STAIN_STATUS_TAG},
    };
    let now = ctx.state.mode_clock.relative_us();
    let Some(buff) = window(&ctx.state.buffs, ctx.slot, now) else {
        return Ok(());
    };
    let Some((basis, end)) = buff_deadline(buff) else {
        return Ok(());
    };
    for (index, target) in ctx.state.targets.iter().enumerate() {
        if target.hp_current == 0 {
            continue;
        }
        if let Some((reason, deadline)) = ctx.reaction_window(
            index,
            [
                (REMORA_STATUS_TAG, GameTargetReason::Remora),
                (STAIN_STATUS_TAG, GameTargetReason::Stain),
            ],
        ) {
            let until = deadline.map_or(end, |(_, until)| until.min(end));
            ctx.against(
                SOURCE,
                index,
                reason,
                ("damage_bonus:LAKSHANA", ExactFraction::from_ratio(bonus)?),
                Some((basis, until)),
                Some(buff.instance_id),
            )?;
        }
    }
    Ok(())
}
