//! Envelope clocks are selected from native event variants and finite contexts.
use super::events::GameEventData;
use ntesim_core::kernel::timing::{ClockDomain, PauseOwner};
pub(crate) fn action(owner: usize, command: usize, active_stop: bool) -> ClockDomain {
    ClockDomain::Action {
        context: PauseOwner {
            owner,
            generation: command as u64,
        },
        advance_during_active_stop: active_stop,
    }
}

pub(crate) fn immediate_callback(event: &GameEventData) -> bool {
    match event {
        GameEventData::ReactionNovaEnd(_) => true, // Same-owner reapplication.
        GameEventData::Content(content) => content.immediate_at_same_timestamp(),
        _ => false,
    }
}
pub(crate) fn domain(event: &GameEventData) -> ClockDomain {
    use GameEventData::*;
    match event {
        CinematicRelease { context } => action(context.owner, context.generation as usize, false),
        HitDelivery { ability_id, .. }
            if ability_id == crate::characters::nitsa::reactions::PASSIVE =>
        {
            ClockDomain::World
        }
        HitDelivery { metadata, .. }
            if metadata
                .packet
                .semantic_tags
                .contains(crate::characters::packet_semantics::DOT_DAMAGE_TAG) =>
        {
            ClockDomain::World
        }
        HitDelivery {
            actor_index,
            command_index,
            ..
        } => action(*actor_index, *command_index, false),
        TargetUnbalance {
            actor_index,
            trigger,
            ..
        } => action(*actor_index, trigger.command_index(), false),
        FollowupHit { packet, .. } => action(packet.actor_index, packet.command_index, false),
        FollowUpAfterSupport { owner, command } => action(*owner, *command, false),
        Content(event) => event.timer_clock(),
        TargetBreakRecovery { .. }
        | ReactionPistil(_)
        | ReactionPistilImpact(_)
        | ReactionScorchTick(_)
        | ReactionScorchRefresh { .. }
        | ReactionNovaDetonate(_)
        | ReactionNovaEnd(_)
        | ReactionRemoraEnd { .. }
        | IncomingDamage { .. }
        | DummyCombat { .. } => ClockDomain::World,
        ActionAdmission { .. }
        | SwitchActor { .. }
        | HpCost { .. }
        | ActorInterrupt { .. }
        | ActorParry { .. }
        | CombatTransition { .. }
        | LiveBranch { .. }
        | LiveEnergyWait { .. }
        | ResumeLiveEnergyWait
        | TargetBreakDamage(_) => ClockDomain::Absolute,
    }
}

/// Project callback-owned deadlines on the declared envelope clock.
pub(crate) fn project_payload(event: &mut GameEventData, paused_us: u64) {
    if let GameEventData::Content(content) = event {
        content.project_pause(paused_us);
    }
}
