use super::*;
use crate::characters::packet_semantics::SUMMON_DAMAGE_TAG;
use crate::simulation::events::{GameEventData, ScheduledGameEvent};
use crate::simulation::metadata::{ActionPacketMetadata, DamageElement};
use crate::simulation::runtime::PreparedExecution;
use ntesim_core::execution::CausalPriority;
use std::sync::Arc;

#[test]
fn dotted_horizon_counts_each_recipient_refreshes_at_cap_and_buffs_only_owner_summons() {
    let ratio = |numerator, denominator| Ratio {
        numerator,
        denominator,
    };
    let mut request = research_request();
    request.relative_duration_us = 34_000_000;
    request.stochastic_crit = None;
    request.actions.truncate(2);
    request.action_metadata.retain(|index, _| *index < 2);
    if let GameActionCommand::InvokeAbility { actor_index, .. } = &mut request.actions[1] {
        *actor_index = 1;
    }

    let owner = &mut request.actors[0];
    owner.character_id = "character:1010".into();
    owner.weapon_id = "weapon:fork_exe".into();
    owner.weapon_tier = 1;
    owner.static_stats.base_atk = 1000;
    owner.static_stats.atk = ratio(1000, 1);
    owner.static_stats.crit_damage_bonus = ratio(1, 2);
    owner.static_stats.damage_bonus = Ratio::zero();
    owner.gear_procs = vec![GearProcConfig::DottedHorizon {
        crit_damage_bonus: ratio(28, 100),
        atk_bonus: ratio(28, 100),
        summon_damage_per_stack: ratio(2, 100),
        duration_us: 20_000_000,
    }];
    let mut ally = owner.clone();
    ally.slot = 1;
    ally.character_id = "character:1025".into();
    ally.weapon_tier = 5;
    ally.gear_procs = vec![GearProcConfig::DottedHorizon {
        crit_damage_bonus: ratio(40, 100),
        atk_bonus: ratio(56, 100),
        summon_damage_per_stack: ratio(4, 100),
        duration_us: 20_000_000,
    }];
    request.actors.push(ally);
    request.targets[0].defense = 0;
    request.targets[0].resistance = Ratio::zero();
    let mut second_target = request.targets[0].clone();
    second_target.target_index = 1;
    request.targets.push(second_target);

    let limits = ExecutionLimits::default();
    let report = run_game_scenario(&request, &limits).unwrap();
    let initial = &report["state_timeline"][0]["inspection"];
    assert_eq!(initial[0]["crit_damage_bonus"], "39/50");
    assert_eq!(initial[1]["crit_damage_bonus"], "9/10");
    let prepared = crate::simulation::validation::validate_and_resolve(&request, &limits).unwrap();
    let direct = prepared[0].as_deref().unwrap().clone();
    let mut chaos = direct.clone();
    let packet = chaos.packet_mut();
    packet.element = Some(DamageElement::Chaos);
    packet.native_damage_type_ex = "EExecutionDamageTypeEX::DAMAGE_TYPE_CHAOS".into();
    chaos.binding.energy_group_id = Some("dotted-horizon-test-aoe".into());
    let mut summon = direct.clone();
    summon
        .packet_mut()
        .semantic_tags
        .insert(SUMMON_DAMAGE_TAG.into());

    let mut run = PreparedExecution::new(&request, 42, &[], &[]).unwrap();
    run.queue.clear();
    run.state.active_actor_index = 1;
    let mut schedule =
        |at: u64, actor_index, target_index, metadata: &ActionPacketMetadata, atk_rate| {
            run.seq += 1;
            run.queue.push(ScheduledGameEvent {
                time_us: at * 1_000_000,
                priority: CausalPriority::HitDelivery,
                seq: run.seq,
                data: GameEventData::HitDelivery {
                    command_index: actor_index,
                    actor_index,
                    target_index,
                    ability_id: metadata.action.ability_id.clone(),
                    damage_effect_id: metadata.packet.damage_effect_id.clone(),
                    atk_rate,
                    scaling_stat: NativeScalingStat::Atk,
                    metadata: Arc::new(metadata.clone()),
                },
            });
        };
    schedule(1, 0, 0, &chaos, Ratio::one());
    schedule(1, 0, 1, &chaos, Ratio::one());
    schedule(1, 0, 0, &summon, Ratio::one());
    schedule(2, 0, 0, &summon, Ratio::one());
    schedule(2, 1, 0, &summon, Ratio::one());
    schedule(3, 1, 0, &chaos, Ratio::one());
    schedule(4, 1, 0, &summon, Ratio::one());
    for at in 3..=10 {
        schedule(at, 0, 0, &chaos, Ratio::one());
    }
    schedule(12, 0, 0, &chaos, Ratio::one());
    schedule(26, 0, 0, &chaos, Ratio::zero());
    schedule(30, 0, 0, &summon, Ratio::one());
    schedule(31, 0, 0, &direct, Ratio::one());
    schedule(32, 0, 0, &summon, Ratio::one());

    run.process_events(&request, &limits, &prepared, &[], &[])
        .unwrap();
    assert!(run.execution_completed, "{:?}", run.halt_diagnostic);
    let hits = &run.hit_receipts;
    // At 1s all three hits settle before either stack. At 2s only the owner
    // receives the two-stack bonus. The ally earns its own T5 stack at 3s.
    assert_eq!(
        hits[..5]
            .iter()
            .map(|hit| hit.rounded_damage)
            .collect::<Vec<_>>(),
        [1280, 1280, 1280, 1331, 1560]
    );
    let ally_summon = hits
        .iter()
        .find(|hit| hit.time_us == 4_000_000 && hit.actor_index == 1)
        .unwrap();
    assert_eq!(ally_summon.rounded_damage, 1622);
    assert_eq!(
        hits.receipts()[0].crit_damage,
        ExactFraction::new(11392, 5).unwrap()
    );
    let tail = &hits[hits.len() - 3..];
    // The cap hit refreshes through 32s. Zero damage does not refresh, and
    // the in-window direct hit remains unmodified by the summon bonus.
    assert_eq!(
        tail.iter()
            .map(|hit| hit.rounded_damage)
            .collect::<Vec<_>>(),
        [1536, 1280, 1280]
    );
    let owner_stacks: Vec<_> = run
        .trace
        .iter()
        .filter(|event| event.event_kind == "dotted_horizon_stack" && event.from_actor == Some(0))
        .map(|event| event.data.as_ref().unwrap().stacks.unwrap())
        .collect();
    assert_eq!(owner_stacks, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 10]);
}
