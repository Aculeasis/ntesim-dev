use crate::characters::exe;
use crate::simulation::{
    ExactFraction, GameActionCommand, GameActorInterruptEvent, GameActorParryEvent, GameHoldInput,
    SourceOccurrenceKind,
    metadata::{InputActionRole, PrimaryActionSlot},
    run_game_scenario_report,
};

use crate::simulation::tests::support::{run_completed_source as run, run_source as execute};

#[test]
fn exe_continuing_nova_rotation_spends_twice_and_keeps_each_summon_source() {
    let result = run(include_str!(
        "../../../../../examples/exe-nova-continuing.nte"
    ));
    let report = &result.report;
    assert!(
        report.game_dps_computed,
        "{:?}",
        report.dps_unavailable_reason
    );
    let count = |effect| {
        report
            .hit_receipts
            .iter()
            .filter(|hit| report.hit_metadata(hit).unwrap().packet.damage_effect_id == effect)
            .count()
    };
    // UltraSkill1 uses four trigger actors with 3 + 3 + 4 + 3 contacts.
    // UltraSkill2 uses one six-contact trigger actor.
    assert_eq!(count(exe::ULTIMATE), 2 * (3 + 3 + 4 + 3));
    assert_eq!(count(exe::ULTIMATE_END), 2 * 6);
    assert!(count(exe::ECHO) > 2);
    assert!(count(exe::QTE) >= 2);
    assert_eq!(report.final_actor_states[2].spent_energy, 2 * 120);
    let inspections = report
        .state_timeline
        .iter()
        .flat_map(|frame| &frame.inspection)
        .filter(|entry| entry.slot == 2)
        .collect::<Vec<_>>();
    // A counter-only change still emits the full slot, including fractional rating.
    assert!(inspections.array_windows().any(|&[before, after]| {
        let mut updated = before.clone();
        updated.counters.clone_from(&after.counters);
        updated == *after
            && before.counters["rating"] != after.counters["rating"]
            && after.counters["rating"].denominator != "1"
            && after.counters.len() == 3
    }));
    assert!(inspections.windows(2).all(|pair| pair[0] != pair[1]));
    assert_eq!(report.relative_elapsed_us, 100_000_000);
    assert!(
        report
            .hit_receipts
            .iter()
            .filter(|hit| report.hit_metadata(hit).unwrap().packet.damage_effect_id == exe::QTE)
            .all(|hit| hit.actor_index == 2 && hit.switch_origin.is_some())
    );
    let draws = report
        .hit_receipts
        .iter()
        .filter_map(|hit| hit.crit_sample.as_ref())
        .flat_map(|sample| &sample.draws)
        .collect::<Vec<_>>();
    assert!(draws.len() > 19 * 2);
    assert!(
        draws
            .windows(2)
            .all(|pair| pair[0].stream != pair[1].stream || pair[1].index > pair[0].index)
    );
    let trace = |kind| {
        report
            .trace
            .iter()
            .filter(move |event| event.event_kind == kind)
    };
    assert_eq!(trace("exe_shader_compile").count(), 2);
    assert!(trace("exe_extra_score").count() > 0);
    assert!(trace("reaction_equipment_window").any(|event| {
        event.to_actor == Some(2)
            && event
                .data
                .as_ref()
                .and_then(|data| data.reaction.as_deref())
                == Some("Nova")
    }));
    assert!(trace("exe_remote_control").any(|event| {
        event.data.as_ref().and_then(|data| data.outcome.as_deref()) == Some("launched")
    }));
    assert_eq!(
        trace("exe_burst_overclock")
            .filter_map(|event| event.data.as_ref()?.stacks)
            .collect::<Vec<_>>(),
        [1, 2, 3, 4]
    );
    assert!(
        trace("dotted_horizon_stack")
            .any(|event| event.data.as_ref().and_then(|d| d.stacks) == Some(10))
    );
}

#[test]
fn exe_can_cut_a_normal_tail_and_resolve_a_held_finish_against_one_dummy() {
    let result = run("options stop=victory crit=fixed;
         exe char lvl=80/80 awakening=0 talent=1 start_energy=120;
         target hp=1400000 max_hp=10000000 def=0 resist%=0 boss=false;
         target hp=1500000 max_hp=10000000 def=0 resist%=0 boss=false;
         target hp=400000 max_hp=10000000 def=0 resist%=0 boss=true;
         active exe;
         exe burst;
         exe attack;
         exe attack[hold=50ms,after=200001us];");
    let report = &result.report;
    assert_eq!(report.final_target_states[0].hp_current, 0);
    assert!(report.final_target_states[1].hp_current > 0);
    assert!(report.final_target_states[2].hp_current > 0);
    let branch = report
        .metadata_catalog
        .iter()
        .find(|metadata| metadata.packet.damage_effect_id == exe::BRANCH)
        .unwrap();
    assert_eq!(branch.action.input_role, Some(InputActionRole::Normal));
    assert_eq!(branch.action.primary_slot, Some(PrimaryActionSlot::Normal));
    let finish = report
        .hit_receipts
        .iter()
        .find(|hit| report.hit_metadata(hit).unwrap().packet.damage_effect_id == exe::EXECUTE)
        .unwrap();
    assert_eq!(finish.target_index, 0);
    let packet = &report.hit_metadata(finish).unwrap().packet;
    assert!(packet.semantic_tags.is_empty());
    assert!(packet.semantic_provenance.is_none());
    assert_eq!(
        packet.packet_kind,
        crate::simulation::metadata::PacketClassification::Standard
    );
    assert_eq!(finish.command_index, None);
    let event = &report.autonomous_events[finish.autonomous_event_index.unwrap()];
    let crate::simulation::GameCausalTrigger::SettledHit { hit_index } = event.trigger else {
        panic!("expected the triggering branch hit");
    };
    let parent = &report.hit_receipts[hit_index];
    assert_eq!(parent.target_index, finish.target_index);
    assert_eq!(
        report.hit_metadata(parent).unwrap().packet.damage_effect_id,
        exe::BRANCH
    );
    let finish_event = report
        .trace
        .iter()
        .find(|event| event.event_kind == "hp_finish")
        .unwrap();
    let data = finish_event.data.as_ref().unwrap();
    assert_eq!(data.hp_before, Some(finish.applied_hp_loss));
    assert_eq!(data.hp_after, Some(0));
    let start = result
        .occurrences
        .iter()
        .filter(|item| item.kind == SourceOccurrenceKind::Action)
        .map(|item| item.started_us)
        .collect::<Vec<_>>();
    // The branch uses the first Normal's 0.2 s exclusive hold gate.
    assert_eq!(start[2] - start[1], 200_001);
    assert_eq!(finish.time_us - start[2], 566_439);
    assert!(
        !report.hit_receipts.iter().any(|hit| report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id
            == exe::NORMAL)
    );
    crate::simulation::tests::assert_native_replay(&result);
}

#[test]
fn exe_a0_earns_frames_and_rating_without_nova_or_a_second_actor() {
    run("options duration=8 crit=fixed;
         exe char lvl=80/80 awakening=0 talent=1;
         target hp=10000000 def=0 resist%=0; active exe;
         repeat 3 { repeat 5 { exe attack; } }
         if .exe.res.frames <= 0 || .exe.res.rating < 100 { let failure=1/0; }");
}

#[test]
fn exe_authored_plunge_height_doubles_the_landing_hit_and_dodge_arms_one_riposte() {
    let setup = "options stop=victory crit=fixed stamina_capacity=100 initial_stamina=100
                 stamina_use_efficiency%=1 stamina_recovery_rate=0;
                 exe char lvl=80/80 awakening=0 talent=1;
                 target hp=10000000 def=0 resist%=0;";
    let plunge = |height| {
        run(&format!(
            "{setup} target hp=10000000 def=0 resist%=0;
             active exe; exe plunge[airtime=500ms,height_bonus%={height}];"
        ))
        .report
    };
    let baseline = plunge(0);
    let highest = plunge(1);
    assert_eq!(baseline.hit_receipts.len(), 2);
    assert_eq!(highest.hit_receipts.len(), 2);
    for (base, high) in baseline.hit_receipts.iter().zip(&highest.hit_receipts) {
        assert_eq!(
            baseline.hit_metadata(base).unwrap().packet.damage_effect_id,
            exe::PLUNGE
        );
        assert_eq!(base.time_us, 633_270);
        assert_eq!(high.time_us, base.time_us);
        assert_eq!(high.target_index, base.target_index);
        assert_eq!(
            high.non_crit_damage,
            base.non_crit_damage
                .mul(ExactFraction::new(2, 1).unwrap())
                .unwrap()
        );
    }
    let dodge = run(&format!(
        "{setup} active exe; exe dash[critical=true]; exe attack; exe attack;"
    ));
    let contacts = dodge
        .report
        .hit_receipts
        .iter()
        .map(|hit| {
            dodge
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                .as_str()
        })
        .collect::<Vec<_>>();
    assert_eq!(contacts, [exe::RIPOSTE, exe::RIPOSTE, exe::NORMAL]);
    let riposte_start = dodge.request.actions[1].timestamp_us();
    assert_eq!(
        [
            dodge.report.hit_receipts[0].time_us - riposte_start,
            dodge.report.hit_receipts[1].time_us - riposte_start,
        ],
        [266_667, 366_667]
    );
    crate::simulation::tests::assert_native_replay(&dodge);
}

#[test]
fn exe_riposte_cancel_checks_the_spawn_before_the_first_contact() {
    let setup = "options stop=victory crit=fixed stamina_capacity=100 initial_stamina=100
        stamina_use_efficiency%=1 stamina_recovery_rate=0;
        exe char lvl=80/80 awakening=0 talent=1;
        target hp=10000000 def=0 resist%=0;
        active exe; exe dash[critical=true]; exe attack;";
    for next in ["jump", "skill[after=0ms]"] {
        let result = run(&format!("{setup} exe {next};"));
        assert_eq!(
            result.request.actions[2].timestamp_us(),
            result.request.actions[1].timestamp_us()
        );
        assert!(result.report.hit_receipts.iter().all(|hit| {
            result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                != exe::RIPOSTE
        }));
        crate::simulation::tests::assert_native_replay(&result);
    }

    let mut request = run(setup).request;
    let start = request.actions[1].timestamp_us();
    for (offset, expected) in [(166_666, 0), (166_668, 2)] {
        request.interrupt_events = vec![GameActorInterruptEvent {
            timestamp_us: start + offset,
            actor_index: 0,
            armor_damage: None,
        }];
        let report = run_game_scenario_report(&request, &Default::default()).unwrap();
        assert!(report.execution_completed);
        assert_eq!(
            report.interrupt_receipts[0].interrupted_command_index,
            Some(1)
        );
        assert_eq!(
            report
                .hit_receipts
                .iter()
                .filter(
                    |hit| report.hit_metadata(hit).unwrap().packet.damage_effect_id == exe::RIPOSTE
                )
                .count(),
            expected
        );
    }
}

#[test]
fn exe_hold_only_applies_to_a_grounded_basic_attack() {
    let setup = "options stop=victory crit=fixed;
        exe char lvl=80/80 awakening=0 talent=1 start_energy=120;
        target hp=10000000 def=0 resist%=0; active exe; exe attack;";
    let error = "Exe hold requires a grounded Basic Attack input";
    for (plain, held) in [
        ("skill", "skill[hold=50ms]"),
        ("burst", "burst[hold=50ms]"),
        (
            "plunge[airtime=500ms,height_bonus%=0]",
            "plunge[airtime=500ms,height_bonus%=0,hold=50ms]",
        ),
    ] {
        let rejected = execute(&format!("{setup} exe {held};"));
        assert!(!rejected.report.execution_completed);
        let message = rejected.diagnostic.unwrap().message;
        assert!(message.contains(error), "{held}: {message}");
        assert_eq!(rejected.request.actions.len(), 1);

        let mut request = run(&format!("{setup} exe {plain};")).request;
        assert_eq!(request.actions[1].timestamp_us(), 550_022);
        request.hold_inputs.insert(
            1,
            GameHoldInput {
                duration_us: 50_000,
                moving: false,
                reserved_stocks: None,
            },
        );
        let message = run_game_scenario_report(&request, &Default::default()).unwrap_err();
        assert!(message.contains(error), "{held}: {message}");
    }
}

#[test]
fn exe_replay_rejects_direct_branch_and_riposte_packets() {
    let mut request = run("options stop=victory crit=fixed;
        exe char lvl=80/80 awakening=0 talent=1;
        target hp=10000000 def=0 resist%=0; active exe; exe attack;")
    .request;
    for (effect, requirement) in [
        (exe::BRANCH, "requires a held Basic Attack input"),
        (exe::RIPOSTE, "requires a Basic Attack after Critical Dodge"),
    ] {
        let GameActionCommand::InvokeAbility {
            damage_effect_id, ..
        } = &mut request.actions[0]
        else {
            panic!("expected a Basic Attack input");
        };
        effect.clone_into(damage_effect_id);
        let error = run_game_scenario_report(&request, &Default::default()).unwrap_err();
        assert!(error.contains(requirement), "{effect}: {error}");
    }
}

#[test]
fn exe_nova_sets_ss_before_remote_control_grants_resources_once_across_targets() {
    // Three awakenings prevent decay between Nova and the QTE hit. SS gives 11 × 1.8 Frames.
    let result = run("options stop=victory crit=fixed;
        blackbird char lvl=80/80 awakening=0 talent=1 start_cycle=100;
        exe char lvl=80/80 awakening=3 talent=1;
        target hp=100000000 def=0 resist%=0;
        target hp=100000000 def=0 resist%=0;
        active blackbird;
        exe swap;
        wait_until(1.05);
        if .exe.res.frames != 19.8 || .exe.res.rating != 800 { let failure=1/0; }");
    let report = &result.report;
    assert_eq!(
        report
            .hit_receipts
            .iter()
            .filter(|hit| report.hit_metadata(hit).unwrap().packet.damage_effect_id == exe::QTE)
            .count(),
        2
    );
}

#[test]
fn exe_gets_one_rating_grant_for_each_blossom_path() {
    for (owner, awakening, rotation) in [
        ("linko", 0, "zero swap;"),
        ("iroi", 0, "iroi skill[hold=400ms]; wait(1); zero swap;"),
        ("linko", 5, "linko skill[sync=\"zero\"];"),
    ] {
        let result = run(&format!(
            "options stop=victory crit=fixed;
            {owner} char lvl=80/80 awakening={awakening} talent=8 start_cycle=100;
            zero char lvl=80/80 awakening=0 talent=8;
            exe char lvl=80/80 awakening=3 talent=1;
            target hp=100000000 def=0 resist%=0; active {owner};
            {rotation} wait(0.8);
            if .exe.res.rating != 200 {{ let failure=1/0; }}"
        ));
        assert_eq!(result.report.reaction_counts.get("Blossom"), Some(&1));
    }
}

#[test]
fn exe_branch_locks_lowest_hp_before_checking_the_execute_threshold() {
    let result = run("options stop=victory crit=fixed;
        exe char lvl=80/80 awakening=0 talent=1 start_energy=120;
        target hp=100000 max_hp=1000000 def=0 resist%=0 boss=false;
        target hp=50000 max_hp=100000 def=0 resist%=0 boss=false;
        active exe; exe burst; exe attack; exe attack[hold=50ms];
        wait_until(21); if .exe.shader_compile.active != 0 { let failure=1/0; }");
    let hits = &result.report.hit_receipts;
    assert_eq!(
        hits.iter()
            .find(|hit| result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                == exe::BRANCH)
            .unwrap()
            .target_index,
        1
    );
    assert!(!hits.iter().any(|hit| {
        result
            .report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id
            == exe::EXECUTE
    }));
}

#[test]
fn exe_redirect_cooldown_is_committed_by_the_montage_marker() {
    let mut request = run("options stop=victory crit=fixed;
        exe char lvl=80/80 awakening=0 talent=1;
        target hp=10000000 def=0 resist%=0; active exe; exe skill;")
    .request;
    for (timestamp_us, expected) in [(50_194, None), (50_196, Some(15_050_195))] {
        request.interrupt_events = vec![GameActorInterruptEvent {
            timestamp_us,
            actor_index: 0,
            armor_damage: None,
        }];
        let report = run_game_scenario_report(&request, &Default::default()).unwrap();
        assert!(report.execution_completed);
        assert_eq!(
            report.interrupt_receipts[0].skill_cooldown_after_us,
            expected
        );
    }
}

#[test]
fn exe_timestamped_parry_requires_an_active_owner() {
    let mut request = run("options stop=victory crit=fixed;
        exe char lvl=80/80 awakening=0 talent=1;
        haniel char lvl=80/80 awakening=0 talent=1;
        target hp=10000000 def=0 resist%=0;
        active haniel; exe swap;")
    .request;
    request.actions[0].set_timestamp_us(1_000_000);
    request.parry_events = vec![GameActorParryEvent::At {
        timestamp_us: 500_000,
        actor_index: 0,
    }];
    let error = run_game_scenario_report(&request, &Default::default()).unwrap_err();
    assert!(
        error.contains("Exe parry requires a living active actor"),
        "{error}"
    );
}

#[test]
fn exe_uses_the_two_shader_markers_on_normals_three_and_four() {
    let result = run(
        "options stop=victory crit=fixed stamina_capacity=400 initial_stamina=400
        stamina_use_efficiency%=1 stamina_recovery_rate=0;
        exe char lvl=80/80 awakening=6 talent=1 start_energy=120;
        target hp=10000000 def=0 resist%=0; active exe;
        repeat 17 { exe dash[parry=true]; wait(1); }
        repeat 5 { exe attack; }
        exe burst; repeat 5 { exe attack; }",
    );
    let attacks = result
        .request
        .actions
        .iter()
        .filter_map(|command| match command {
            crate::simulation::GameActionCommand::InvokeAbility {
                ability_id,
                timestamp_us,
                ..
            } if ability_id == exe::MELEE => Some(*timestamp_us),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(attacks.len(), 10);
    let spawns = result
        .report
        .trace
        .iter()
        .filter(|event| event.event_kind == "exe_echo_spawn")
        .map(|event| event.time_us)
        .collect::<Vec<_>>();
    for expected in [
        attacks[4] + 99_790,
        attacks[7] + 283_229,
        attacks[7] + 483_527,
        attacks[8] + 66_430,
        attacks[8] + 649_616,
    ] {
        assert!(
            spawns.contains(&expected),
            "missing Echo at {expected}, spawns={spawns:?}"
        );
    }
    assert!(!spawns.contains(&(attacks[4] + 516_437)));
}

fn overclock_times(report: &crate::simulation::GameScenarioReport) -> Vec<u64> {
    report
        .trace
        .iter()
        .filter(|event| event.event_kind == "exe_burst_overclock")
        .map(|event| event.time_us)
        .collect()
}

#[test]
fn officer_whisker_gets_exe_a4_and_has_its_own_allowance_beside_hootie() {
    let rotation = |awakening: &str| {
        let result = run(&format!(
            "options stop=victory strict=false swap_delay=200ms;
            haniel char lvl=80/80 awakening=[1,2,3,4,5,6] talent=8;
            haniel add weapon=fork_policerat refine=1 lvl=80/80;
            exe char lvl=80/80 awakening={awakening} talent=8;
            target hp=1000000000 lvl=80 resist%=0.2 boss=false;
            target hp=1000000000 lvl=80 resist%=0.2 boss=false;
            active haniel; haniel arc; exe attack:5;
            haniel skill; exe attack:5;"
        ));
        let report = &result.report;
        let first = |effect: &str| {
            report
                .hit_receipts
                .iter()
                .find(|hit| report.hit_metadata(hit).unwrap().packet.damage_effect_id == effect)
                .unwrap()
        };
        let ensemble = first(crate::characters::haniel::hootie::ENSEMBLE).time_us;
        assert!(ensemble > 2_000_000);
        assert_eq!(
            overclock_times(report),
            [1_000_000, 2_000_000, ensemble, ensemble]
        );
        crate::simulation::tests::assert_native_replay(&result);
        first(crate::weapons::police_rat::arc::DAMAGE_EFFECT_ID).non_crit_damage
    };
    let base = rotation("[]");
    assert_eq!(
        rotation("[4]"),
        base.mul(ExactFraction::new(11, 10).unwrap()).unwrap()
    );
}

#[test]
fn exe_overclock_after_ivory_dream_is_independent_of_declaration_order() {
    let exe = "exe char lvl=80/80 awakening=0 talent=8;";
    let iroi = "iroi char lvl=80/80 awakening=0 talent=8 start_energy=100 start_moon=100;";
    let rotation = |first, second| {
        let result = run(&format!(
            "options duration=80 seed=42 crit=fixed;
            {first} {second}
            target hp=100000000 def=1080 resist%=0;
            active iroi;
            iroi skill[hold=400ms]; wait_until(5); iroi burst; wait_until(9.5); exe swap;
            wait_until(26);
            while .iroi.burst.ready == 0 && .time < 64 {{ iroi attack:4; }}
            iroi burst; wait(1); exe swap; exe attack:5; wait(80);"
        ));
        let report = &result.report;
        assert_eq!(
            overclock_times(report),
            [1_500_000, 3_000_000, 23_004_747, 24_504_747]
        );
        let hits = report
            .hit_receipts
            .iter()
            .map(|hit| {
                let is_exe = result.request.actors[hit.actor_index].character_id == exe::ID;
                (hit.time_us, is_exe, hit.scaling_rate, hit.rounded_damage)
            })
            .collect::<Vec<_>>();
        let exe_damage: u64 = hits.iter().filter(|hit| hit.1).map(|hit| hit.3).sum();
        assert_eq!(exe_damage, 3_232);
        hits
    };
    assert_eq!(rotation(exe, iroi), rotation(iroi, exe));
}

#[test]
fn exe_overclock_counts_distinct_lambs_and_preserves_a_live_lamb_on_reapplication() {
    // Gun Support and its first AI hit spend the same allowance. Syringe has its own.
    for (ally, expected) in [
        ("", vec![1_000_000, 1_500_000]),
        (
            "mint char lvl=80/80 awakening=0 talent=8;",
            vec![1_000_000, 1_500_000, 2_000_000, 4_000_000],
        ),
    ] {
        let result = run(&format!(
            "options duration=18 crit=fixed;
            iroi char lvl=80/80 awakening=0 talent=8 start_cycle=100;
            exe char lvl=80/80 awakening=0 talent=8;
            {ally}
            target hp=1000000000 def=0 resist%=0;
            active iroi;
            iroi skill[hold=400ms]; wait_until(1); exe swap;
            wait_until(13); iroi skill[hold=400ms]; wait(18);"
        ));
        assert_eq!(overclock_times(&result.report), expected);
        assert!(
            result
                .report
                .hit_receipts
                .iter()
                .any(|hit| hit.time_us == 13_500_000)
        );
    }
}

#[test]
fn exe_overclock_keeps_underboss_on_skill_playback_and_replaces_it_on_burst() {
    // End Time Stop early so the replay's Cat hits land before Underboss expires.
    let result = run("options duration=80 crit=fixed swap_delay=200ms;
        hotori char lvl=80/80 awakening=0 talent=8;
        nanally char lvl=80/80 awakening=[1,2] talent=8 start_energy=100;
        exe char lvl=80/80 awakening=0 talent=8;
        target hp=1000000000 def=1080 resist%=0.2;
        interrupt hotori at=29s; active hotori;
        hotori skill; nanally swap; nanally skill;
        wait_until(18); nanally burst; nanally attack:3; hotori burst;
        wait(10); nanally swap;
        while .nanally.burst.ready == 0 && .time < 65 { nanally attack:5; }
        nanally burst; nanally attack:5; wait(80);");
    let report = &result.report;
    let mut melee = Vec::new();
    let mut replayed = Vec::new();
    for hit in &report.hit_receipts {
        match report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id
            .as_str()
        {
            "GE_Player_Nanally_Cat_Melee1_Damage" | "GE_Player_Nanally_Cat_Melee2_Damage" => {
                melee.push(hit.time_us);
            }
            "GE_Player_Nanally_Cat_Skill_Damage" => replayed.push(hit.time_us),
            _ => {}
        }
    }
    assert_eq!(melee.len(), 4);
    assert_eq!(replayed.len(), 5);
    assert!(melee[1] < replayed[0] && replayed[4] < melee[2]);
    assert_eq!(overclock_times(report), melee);
}

#[test]
fn exe_gets_a_fresh_stack_allowance_for_a_replayed_hootie_after_expiry() {
    let result = run("options duration=48 crit=fixed;
        hotori char lvl=80/80 awakening=[] talent=8 start_energy=120;
        haniel char lvl=80/80 awakening=[2] talent=8;
        exe char lvl=80/80 awakening=[] talent=8;
        target hp=1000000000 def=0 resist%=0;
        target hp=1000000000 def=0 resist%=0;
        active hotori; hotori skill; wait_until(2);
        haniel swap; haniel skill; haniel attack:5;
        hotori swap; wait_until(26); hotori burst;
        repeat 11 { hotori attack; }
        hotori attack; hotori attack:4; wait(60);");
    // Both Hooties share one recorded command. Each contributes two
    // Burst Overclock stacks from its first Ensemble.
    let stacks: Vec<_> = result
        .report
        .trace
        .iter()
        .filter(|event| event.event_kind == "exe_burst_overclock")
        .map(|event| event.data.as_ref().unwrap().stacks.unwrap())
        .collect();
    assert_eq!(stacks, [1, 2, 3, 4]);
    let ensembles: Vec<_> = result
        .report
        .hit_receipts
        .iter()
        .filter(|hit| {
            result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_Player_Haniel_Skill2_Damage"
        })
        .collect();
    assert_eq!(ensembles.len(), 4);
    assert_eq!(ensembles[0].cast_instance, ensembles[1].cast_instance);
    assert_eq!(ensembles[2].cast_instance, ensembles[3].cast_instance);
    assert_ne!(ensembles[0].cast_instance, ensembles[2].cast_instance);
    crate::simulation::tests::assert_native_replay(&result);

    // Only Haniel leaves combat. Exe keeps the two stacks already earned.
    let mut request = result.request;
    request.combat_transition_events = [(10_000_000, true), (11_000_000, false)]
        .map(
            |(timestamp_us, leaving)| crate::simulation::GameActorCombatTransitionEvent {
                timestamp_us,
                actor_index: 1,
                leaving,
            },
        )
        .into();
    let report = run_game_scenario_report(&request, &Default::default()).unwrap();
    assert!(report.execution_completed, "{:?}", report.halt_diagnostic);
    assert_eq!(overclock_times(&report), overclock_times(&result.report));
}

#[test]
fn exe_echoes_do_not_feed_hootie_and_a_refresh_does_not_restore_its_stack_allowance() {
    let result = run("options stop=victory crit=fixed;
        haniel char lvl=80/80 awakening=[2,6] talent=1 start_energy=120;
        exe char lvl=80/80 awakening=0 talent=1;
        target hp=1000000000 def=0 resist%=0 original_atk=1000;
        active haniel; haniel skill, burst; exe swap;
        repeat 4 { repeat 5 { exe attack; } }
        wait_until(21);
        if .haniel.hootie.active != 1 { let failure=1/0; }
        haniel swap; haniel skill; exe swap;
        repeat 4 { repeat 5 { exe attack; } }");
    use crate::characters::haniel::hootie::{ENSEMBLE, EXTRA};
    let hits = &result.report.hit_receipts;
    assert!(hits.iter().any(|hit| {
        result
            .report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id
            == exe::ECHO
    }));
    let ensembles = hits
        .iter()
        .filter(|hit| {
            result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                == ENSEMBLE
        })
        .map(|hit| hit.command_index)
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        ensembles.len(),
        2,
        "Harmony should trigger both before and after the refresh"
    );
    for hit in hits.iter().filter(|hit| {
        matches!(
            result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                .as_str(),
            ENSEMBLE | EXTRA
        )
    }) {
        assert!(hits.iter().any(|source| {
            source.time_us == hit.time_us
                && source.active_actor_index == source.actor_index
                && !exe::is_echo(
                    &result
                        .report
                        .hit_metadata(source)
                        .unwrap()
                        .packet
                        .damage_effect_id,
                )
                && !matches!(
                    result
                        .report
                        .hit_metadata(source)
                        .unwrap()
                        .packet
                        .damage_effect_id
                        .as_str(),
                    ENSEMBLE | EXTRA
                )
        }));
    }
    assert_eq!(
        result
            .report
            .trace
            .iter()
            .filter(|event| event.event_kind == "exe_burst_overclock")
            .filter_map(|event| event.data.as_ref()?.stacks)
            .collect::<Vec<_>>(),
        [1, 2]
    );
}

#[test]
fn exe_interruption_cancels_the_ultimate_before_trigger_spawn_and_keeps_spawned_trains() {
    let source = "options duration=12 crit=fixed;
        exe char lvl=80/80 awakening=0 talent=1 start_energy=120;
        target hp=10000000 def=0 resist%=0; active exe; exe burst; wait(.duration);";
    let mut request = run(source).request;
    for (time, expected) in [(3_000_401, 0), (3_000_403, 19)] {
        request.interrupt_events = vec![GameActorInterruptEvent {
            timestamp_us: time,
            actor_index: 0,
            armor_damage: None,
        }];
        let report = run_game_scenario_report(&request, &Default::default()).unwrap();
        assert!(report.execution_completed);
        assert_eq!(
            report
                .hit_receipts
                .iter()
                .filter(|hit| matches!(
                    report
                        .hit_metadata(hit)
                        .unwrap()
                        .packet
                        .damage_effect_id
                        .as_str(),
                    exe::ULTIMATE | exe::ULTIMATE_END
                ))
                .count(),
            expected
        );
        assert_eq!(
            report.interrupt_receipts[0].interrupted_command_index,
            Some(0)
        );
    }
}

#[test]
fn exe_six_awakenings_extend_shader_only_for_the_boss_below_five_percent() {
    let result = run("options stop=victory crit=fixed;
        exe char lvl=80/80 awakening=6 talent=10,10,10,1 start_energy=120;
        target hp=400000 max_hp=10000000 def=0 resist%=0 boss=true;
        target hp=500000 max_hp=10000000 def=0 resist%=0 boss=true;
        target hp=1400000 max_hp=10000000 def=0 resist%=0 boss=false;
        active exe; exe burst; exe attack; exe attack[hold=50ms];");
    let report = result.report;
    let finish = report
        .hit_receipts
        .iter()
        .filter(|hit| report.hit_metadata(hit).unwrap().packet.damage_effect_id == exe::EXECUTE)
        .map(|hit| hit.target_index)
        .collect::<Vec<_>>();
    assert_eq!(finish, [0]);
    assert!(report.final_target_states[1].hp_current > 0);
    assert!(report.final_target_states[2].hp_current > 0);
    assert!(
        report.hit_receipts.iter().any(|hit| report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id
            == exe::SHOCKWAVE)
    );
}

#[test]
fn exe_awakenings_use_live_atk_resistance_and_credited_frame_healing() {
    let compare = |awakening, action| {
        run(&format!(
            "options stop=victory crit=fixed;
             exe char lvl=80/80 awakening={awakening} talent=1 start_hp%=0.9;
             target hp=10000000 def=0 resist%=0.2;
             target hp=10000000 def=0 resist%=0.2 control_immune=true;
             active exe; {action};"
        ))
        .report
    };
    let base = compare("0", "exe attack")
        .hit_receipts
        .remove(0)
        .non_crit_damage;
    for (awakening, n, d) in [("[1]", 1, 1), ("[2]", 11, 10), ("[4]", 11, 10)] {
        assert_eq!(
            compare(awakening, "exe attack").hit_receipts[0].non_crit_damage,
            base.mul(ExactFraction::new(n, d).unwrap()).unwrap()
        );
    }
    let skill_base = compare("0", "exe skill");
    let a3 = compare("[3]", "exe skill");
    assert_eq!(
        a3.hit_receipts[0].non_crit_damage,
        skill_base.hit_receipts[0]
            .non_crit_damage
            .mul(ExactFraction::new(19, 16).unwrap())
            .unwrap()
    );
    assert_eq!(
        a3.hit_receipts[0].non_crit_damage,
        a3.hit_receipts[1].non_crit_damage
    );
    assert_eq!(
        a3.trace
            .iter()
            .filter(|event| event.event_kind == "exe_a3_pull")
            .filter_map(|event| event.data.as_ref()?.outcome.as_deref())
            .collect::<Vec<_>>(),
        ["pulled", "control_immune"]
    );
    let heals = compare("[6]", "exe attack").healing_receipts;
    assert_eq!(heals.len(), 1);
    // Both targets receive one packet group. 676 ATK × 0.4 Frame × 0.02.
    assert_eq!(heals[0].base, ExactFraction::new(676, 125).unwrap());
}

#[test]
fn exe_nonprefix_three_awakenings_keep_rating_through_time_and_incoming_damage() {
    run("options stop=victory crit=fixed;
        exe char lvl=80/80 awakening=[1,4,6] talent=1;
        target hp=10000000 def=0 resist%=0;
        incoming exe at=2 damage=50;
        active exe; exe attack; wait_until(3);
        if .exe.res.rating != 5 { let failure=1/0; }");
}

#[test]
fn exe_uses_the_strict_hp_threshold_at_the_mark_and_extends_shader_once() {
    let rotation = |awakening, boss, hp| {
        run(&format!(
            "options stop=victory crit=fixed;
             exe char lvl=80/80 awakening={awakening} talent=1 start_energy=120;
             target hp={hp} max_hp=10000000 def=0 resist%=0 boss={boss};
             active exe; exe burst; exe attack; exe attack[hold=50ms];"
        ))
    };
    for (awakening, boss, threshold) in [(0, false, 1_500_000), (6, true, 500_000)] {
        let calibration = rotation(awakening, boss, 10_000_000);
        let mark = calibration
            .report
            .hit_receipts
            .iter()
            .find(|hit| {
                calibration
                    .report
                    .hit_metadata(hit)
                    .unwrap()
                    .packet
                    .damage_effect_id
                    == exe::BRANCH
            })
            .unwrap()
            .time_us
            - 50_497;
        let prior_loss = calibration
            .report
            .hit_receipts
            .iter()
            .filter(|hit| hit.time_us < mark)
            .map(|hit| hit.applied_hp_loss)
            .sum::<u64>();
        for (start_hp, finished) in [
            (threshold + prior_loss, false),
            (threshold + prior_loss - 1, true),
        ] {
            let result = rotation(awakening, boss, start_hp);
            assert_eq!(
                result
                    .report
                    .hit_receipts
                    .iter()
                    .filter(|hit| result
                        .report
                        .hit_metadata(hit)
                        .unwrap()
                        .packet
                        .damage_effect_id
                        == exe::EXECUTE)
                    .count(),
                usize::from(finished)
            );
            run(&format!(
                "{} wait_until(21); if .exe.shader_compile.active != {} {{ let failure=1/0; }}",
                result.source,
                usize::from(finished)
            ));
        }
    }
}

#[test]
fn exe_six_awakenings_unlock_omega_and_triple_the_first_normal_frame_gain() {
    let result = run(
        "options stop=victory crit=fixed stamina_capacity=400 initial_stamina=400
         stamina_use_efficiency%=1 stamina_recovery_rate=0;
         exe char lvl=80/80 awakening=6 talent=1;
         target hp=10000000 def=0 resist%=0; active exe;
         repeat 17 { exe dash[parry=true]; wait(1); }
         if .exe.res.rating != 5000 { let failure=1/0; }
         exe attack; wait(1);
         if .exe.res.frames != 1.2 { let failure=1/0; }",
    );
    assert_eq!(result.report.hit_receipts.len(), 1);
    assert_eq!(
        result
            .report
            .hit_metadata(&result.report.hit_receipts[0])
            .unwrap()
            .packet
            .damage_effect_id,
        exe::NORMAL
    );
}

#[test]
fn exe_awakened_chaos_damage_follows_rating_above_and_below_ss() {
    let simulate = |awakening| {
        run(&format!(
            "options stop=victory crit=fixed stamina_capacity=100 initial_stamina=100
             stamina_use_efficiency%=1 stamina_recovery_rate=0;
             exe char lvl=80/80 awakening={awakening} talent=1;
             target hp=10000000 def=0 resist%=0; active exe;
             repeat 4 {{ exe dash[parry=true]; wait(0.9); }}
             exe attack; wait(4); exe attack;"
        ))
        .report
        .hit_receipts
    };
    let base = simulate("0");
    let a1 = simulate("[1]");
    assert_eq!(a1.len(), 2);
    assert_eq!(
        a1[0].non_crit_damage,
        base[0]
            .non_crit_damage
            .mul(ExactFraction::new(6, 5).unwrap())
            .unwrap()
    );
    assert_eq!(a1[1].non_crit_damage, base[1].non_crit_damage);
}
