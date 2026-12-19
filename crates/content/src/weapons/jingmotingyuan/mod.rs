pub(crate) mod arc;
pub(crate) const PARAMETERS: &[(&str, bool)] = &[
    ("buff_tingyuan_CD", false),
    ("buff_tingyuan_CritDamageUp", true),
    ("buff_tingyuan_HPreduce", true),
    ("buff_tingyuan_CD2", false),
    (arc::HARSH, true),
    (arc::NAGGING, true),
];
use crate::runtime_api::CallbackContext;
use crate::simulation::state::TimedBuffDeclaration;
use crate::simulation::{ExactFraction, GearProcConfig};
use ntesim_core::buffs::dispatch::{BuffRecipient, BuffStackingScope, DecayPolicy, RefreshPolicy};
use std::collections::BTreeMap;

pub(crate) const BUFF_ID: &str = "jingmotingyuan.hp_cost_crit_damage";
pub(crate) const SOURCE: &str = "weapon:fork_jingmotingyuan";
pub(crate) const MAX_STACKS: u32 = 4;

pub(crate) fn on_hp_consumed(
    ctx: &mut CallbackContext<'_>,
    actor_index: usize,
    actual_hp_loss: u64,
) -> Result<(), String> {
    if actual_hp_loss == 0 {
        return Ok(());
    }
    for proc in &ctx.request.actors[actor_index].gear_procs {
        let GearProcConfig::JingmotingyuanCrit {
            crit_damage_bonus,
            duration_us,
        } = proc
        else {
            continue;
        };
        let bonus = ExactFraction::from_ratio(*crit_damage_bonus)?;
        let declaration = TimedBuffDeclaration {
            id: BUFF_ID.into(),
            source: SOURCE.into(),
            recipient: BuffRecipient::SelfActor,
            duration_us: *duration_us,
            stacking_scope: BuffStackingScope::PerSource,
            refresh_policy: RefreshPolicy::Reset,
            max_stacks: MAX_STACKS,
            decay_policy: DecayPolicy::AllAtOnce,
            stat_modifiers: BTreeMap::from([("crit_damage_bonus".into(), bonus)]),
        };
        ctx.state.apply_buff(actor_index, declaration)?;
        let deadline = ctx
            .state
            .current_time_us
            .checked_add(*duration_us)
            .ok_or("Silent Garden expiry overflow")?;
        crate::runtime_api::schedule_buff_expiry(
            ctx.queue,
            ctx.sequence,
            ctx.request.absolute_limit_us,
            deadline,
        )?;
        ctx.state.max_proc_depth_reached = ctx.state.max_proc_depth_reached.max(1);
        ctx.trace.detail(|| crate::simulation::GameEventReceipt {
            time_us: ctx.state.current_time_us,
            phase: "ProcCallback".into(),
            event_kind: "jingmotingyuan_crit_stack".into(),
            active_actor: ctx.state.active_actor_index,
            hit_index: None,
            from_actor: Some(actor_index),
            to_actor: Some(actor_index),
            energy_change: None,
            energy_fanout: None,
            data: Some(crate::simulation::GameEventPayload {
                consumed: Some(u32::try_from(actual_hp_loss).unwrap_or(u32::MAX)),
                expires_at_us: Some(deadline),
                ..Default::default()
            }),
        });
    }
    Ok(())
}
