use super::*;
use crate::formula::Ratio;
use crate::simulation::{ExactFraction, GameActionCommand, GameTargetBreakProfileConfig};

fn discord_switch_request(fraction: Option<Ratio>) -> GameScenarioRequest {
    let mut request = crate::simulation::tests::research_request();
    request.actions = [0, 1_300_000]
        .into_iter()
        .enumerate()
        .map(|(index, timestamp_us)| GameActionCommand::SwitchActor {
            timestamp_us,
            target_actor_index: index + 1,
            cooldown_us: 0,
        })
        .collect();
    request.action_metadata.clear();
    request.stochastic_crit = None;

    let mut actors = Vec::new();
    for (slot, character_id) in [
        "character:1003", // Incantation: applies Scorch when switched to Chaos.
        "character:1054", // Daffodil: Chaos and the assumed B2 cap effect.
        "character:1020", // Psyche: creates Nova while Scorch is live.
    ]
    .into_iter()
    .enumerate()
    {
        let mut actor = request.actors[0].clone();
        actor.slot = slot;
        actor.character_id = character_id.into();
        actor.initial_cycle = 100;
        actor.static_stats.cycle_intensity = Ratio::zero();
        actor.gear_procs.clear();
        actors.push(actor);
    }
    request.actors = actors;

    request.targets[0].original_atk = Some(1000);
    request.targets[0].break_profile = Some(GameTargetBreakProfileConfig {
        capacity: Ratio {
            numerator: 100,
            denominator: 1,
        },
        current_gauge: Ratio {
            numerator: 100,
            denominator: 1,
        },
        broken_duration_us: 1_000_000,
        discord_fraction: fraction,
    });
    request
}

#[test]
fn daffodil_discord_admission_errors_leave_switch_state_unchanged() {
    for target in [0, 1] {
        let fraction = None;
        let mut request = discord_switch_request(fraction);
        request.targets.push(request.targets[0].clone());
        request.targets[1].target_index = 1;
        request.targets[1 - target].break_profile = None;
        request.aim_targets = [(0, target), (1, target)].into();
        let mut execution = PreparedExecution::new(&request, request.seed, &[], &[]).unwrap();
        execution
            .advance_to(&request, &ExecutionLimits::default(), &[], 1_299_999)
            .unwrap();

        let active_before = execution.state.active_actor_index;
        let cycle_before = execution.state.actors[1].cycle.current();
        let queue_before = execution.queue.len();
        let sequence_before = execution.seq;
        let trace_before = execution.trace.len();
        let buff_ids_before = execution
            .state
            .buffs
            .instances()
            .iter()
            .map(|buff| buff.id.clone())
            .collect::<Vec<_>>();
        let break_before = execution.state.targets[target]
            .break_state
            .as_ref()
            .unwrap();
        let cap_before = break_before.capacity;
        let gauge_before = break_before.gauge;

        let error = execution.switch_actor(&request, &[], 1, 2, 0).unwrap_err();
        assert!(error.contains("discord_fraction"), "{error}");
        assert_eq!(execution.state.active_actor_index, active_before);
        assert_eq!(execution.state.actors[1].cycle.current(), cycle_before);
        assert_eq!(execution.queue.len(), queue_before);
        assert_eq!(execution.seq, sequence_before);
        assert_eq!(execution.trace.len(), trace_before);
        assert_eq!(
            execution
                .state
                .buffs
                .instances()
                .iter()
                .map(|buff| buff.id.clone())
                .collect::<Vec<_>>(),
            buff_ids_before
        );
        let break_after = execution.state.targets[target]
            .break_state
            .as_ref()
            .unwrap();
        assert_eq!(break_after.capacity, cap_before);
        assert_eq!(break_after.gauge, gauge_before);
        assert_eq!(cap_before, ExactFraction::new(100, 1).unwrap());
    }
}

#[test]
fn discord_with_locked_blade_draw_deducts_gauge_without_reducing_capacity() {
    let mut request = discord_switch_request(Some(Ratio {
        numerator: 1,
        denominator: 5,
    }));
    let daffodil = &mut request.actors[1];
    daffodil.character_level = 1;
    daffodil.character_max_level = Some(20);
    daffodil.talent_levels = Some([1, 1, 1]);
    daffodil.purchased_skill_level = 1;
    daffodil.purchased_qte_level = Some(1);
    let mut execution = PreparedExecution::new(&request, request.seed, &[], &[]).unwrap();
    execution
        .advance_to(&request, &ExecutionLimits::default(), &[], 1_299_999)
        .unwrap();
    assert!(execution.switch_actor(&request, &[], 1, 2, 0).unwrap());
    let bar = execution.state.targets[0].break_state.as_ref().unwrap();
    assert_eq!(bar.capacity, ExactFraction::new(100, 1).unwrap());
    assert_eq!(bar.gauge, ExactFraction::new(155, 2).unwrap());
}
