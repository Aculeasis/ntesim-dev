use crate::simulation::GameActionCommand;

const PREFIX: &str = "options stop=victory crit=random;
    mint char lvl=80/80 awakening=0 talent=1 start_energy=0;
    zero char lvl=80/80 awakening=0 talent=1 start_energy=100;
    target hp=100000000 def=0 resist%=0; active mint;";

use crate::simulation::tests::support::run_source as run;

#[test]
fn source_readiness_is_available_off_field_and_cooldowns_expire_on_native_time() {
    let result = run(&format!(
        "{PREFIX}
        if !.mint.skill.ready || .mint.skill.cd!=0 || .mint.burst.ready
            || !.zero.burst.ready {{let assertion_failure=1/0;}}
        mint skill;
        if .mint.skill.ready || .mint.skill.cd<=0 || .mint.skill.cd+.time!=6.182791 {{let assertion_failure=1/0;}}
        zero attack;
        if .mint.skill.ready || !.zero.skill.ready {{let assertion_failure=1/0;}}
        wait_until(6.182790);
        if .mint.skill.ready || .mint.skill.cd!=0.000001 {{let assertion_failure=1/0;}}
        wait(0.000001);
        if !.mint.skill.ready || .mint.skill.cd!=0 {{let assertion_failure=1/0;}}
        mint skill;"
    ));
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    let skills = result.request.actions.iter().filter(|command| matches!(command,
        GameActionCommand::InvokeAbility { ability_id, .. } if ability_id=="GA_Mint019_Skill"
    )).count();
    assert_eq!(skills, 2);
}

#[test]
fn source_blackbird_skill_permission_expires_at_its_world_deadline() {
    // Field exit suspends the form, while Mint's cinematic pauses the
    // permission timer. This lets the permission expire inside the form.
    let prefix = "options duration=74 crit=fixed;
        blackbird char lvl=80/80 awakening=0 talent=8 start_energy=100;
        mint char lvl=80/80 awakening=0 talent=8 start_energy=100;
        target hp=1000000000 def=0 resist%=0; active blackbird;
        blackbird burst; blackbird attack:5;
        mint swap; mint burst; wait(19); blackbird swap;
        wait(.blackbird.mods.skill_permission - 0.000001);
        if !.blackbird.skill.ready { let early=1/0; }";
    let before = run(&format!("{prefix} blackbird skill; wait(80);"));
    assert!(before.report.success, "{:?}", before.diagnostic);
    super::assert_native_replay(&before);
    for advance in ["0.000001", "0.000002"] {
        let expired = run(&format!(
            "{prefix} wait({advance});
            if !.blackbird.transformed.active || .blackbird.mods.skill_permission
                || .blackbird.skill.ready {{ let late=1/0; }}
            blackbird skill;"
        ));
        let rejection = expired
            .report
            .rejected_action
            .as_ref()
            .expect("permission rejection");
        assert_eq!(rejection.actor_index, 0);
        assert!(
            expired
                .diagnostic
                .as_ref()
                .unwrap()
                .message
                .contains("permission has expired")
        );
        super::assert_native_replay(&expired);
    }
}

#[test]
fn source_hotori_readiness_uses_exact_owner_resource_prerequisites_off_field() {
    let result = run("options stop=victory crit=fixed;
        mint char lvl=80/80 awakening=0 talent=1;
        hotori char lvl=80/80 awakening=0 talent=1 start_energy=0;
        target hp=100000000 def=0 resist%=0; active mint;
        if .hotori.skill.ready || .hotori.burst.ready {let assertion_failure=1/0;}
        wait_until(10);
        if .hotori.skill.ready {let assertion_failure=1/0;}
        wait_until(10.000001);
        if !.hotori.skill.ready || .hotori.burst.ready {let assertion_failure=1/0;}
        wait_until(20);
        if !.hotori.burst.ready || .hotori.energy!=120 {let assertion_failure=1/0;}");
    // Native Timepiece grows at6/s: exactly60 rejects Skill, >60 permits it,
    // and exactly120 permits Burst.
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    assert_eq!(result.report.total_events_processed, 0);
}

#[test]
fn support_becomes_ready_when_the_character_can_return() {
    let prefix = PREFIX.replace("start_energy=100", "start_energy=100 start_cycle=100");
    let result = run(&format!(
        "{prefix} zero swap;
        wait(899999us);
        if .mint.support.ready {{let fail=1/0;}}
        wait(1us);
        if !.mint.support.ready {{let fail=1/0;}}
        mint swap;"
    ));
    super::support::assert_completed_source(&result);
    assert_eq!(
        result
            .report
            .trace
            .iter()
            .filter(|e| e.event_kind == "support_dispatch")
            .count(),
        1
    );
}

#[test]
fn source_support_queries_do_not_dispatch_spend_advance_or_draw_rng() {
    let prefix = PREFIX.replace("start_energy=0", "start_energy=0 start_cycle=100");
    let baseline = run(&format!("{prefix} zero attack;"));
    let observed = run(&format!(
        "{prefix}
        repeat 5 {{
            if !.zero.support.ready || .mint.support.ready {{let assertion_failure=1/0;}}
        }}
        zero attack;
        if .zero.support.ready {{let assertion_failure=1/0;}}"
    ));
    assert!(
        observed.report.success && observed.report.execution_completed,
        "{:?}",
        observed.diagnostic
    );
    super::assert_same_combat(&observed.report, &baseline.report);
    assert!(observed.report.action_metadata_ledger.iter().any(|entry| {
        observed
            .report
            .action_metadata(entry)
            .unwrap()
            .action
            .input_role
            == Some(crate::simulation::metadata::InputActionRole::Qte)
    }));
}

#[test]
fn source_rechecks_admission_after_an_implicit_support_and_incoming_event() {
    let prefix = PREFIX.replace("start_energy=0", "start_energy=0 start_cycle=100");
    let result = run(&format!(
        "{prefix}
        incoming zero at=0.3 damage=100000000;
        if .zero.skill.ready {{zero skill;}} else {{let assertion_failure=1/0;}}"
    ));
    assert!(!result.report.success && !result.report.execution_completed);
    let rejected = result.report.rejected_action.as_ref().unwrap();
    assert_eq!(rejected.actor_index, 1);
    assert!(result.report.final_actor_states[1].hp == 0);
    assert!(
        result
            .diagnostic
            .as_ref()
            .is_some_and(|diagnostic| diagnostic.message.contains("DEFEATED_ACTOR"))
    );
}

#[test]
fn source_initial_readiness_agrees_with_native_admission_for_all_released_owners() {
    let owners = crate::registry::character_descriptors().unwrap();
    assert_eq!(owners.len(), ntesim_data::character::released_ids().count());
    let mut mismatches = Vec::new();
    for owner in owners {
        for action in ["skill", "burst"] {
            let name = owner.slug;
            let source = format!(
                "options stop=victory crit=fixed;
                {name} char lvl=80/80 awakening=0 talent=1;
                target hp=100000000 def=0 resist%=0; active {name};
                if 0 {{{name} {action};}}
                wait(.{name}.{action}.ready/1000000);"
            );
            let observed = run(&source);
            assert!(
                observed.report.success && observed.report.execution_completed,
                "{name} {action}: {:?}",
                observed.diagnostic
            );
            let query = &observed.occurrences[0];
            let ready = query.completed_us.unwrap() - query.started_us == 1;
            let (_, config) = crate::dsl::inspection::prepare(&source).unwrap();
            let mut request = observed.request;
            request.input_time_contexts.clear();
            request.actions = vec![
                config.actors[0].projection.public_actions[action]
                    .command
                    .clone(),
            ];
            let native =
                match crate::simulation::run_game_scenario_report(&request, &Default::default()) {
                    Ok(report) => report,
                    Err(error) => {
                        mismatches.push(format!("{name} {action}: {error}"));
                        continue;
                    }
                };
            let admitted = native
                .action_metadata_ledger
                .iter()
                .any(|entry| entry.command_indices.contains(&0));
            if ready != admitted {
                mismatches.push(format!(
                    "{name} {action}: ready={ready}, admitted={admitted}, {:?}",
                    native.halt_diagnostic
                ));
            }
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

#[test]
fn source_recast_queries_match_the_next_input_for_every_owner() {
    use crate::simulation::GameAdmissionReason;

    for owner in crate::registry::character_descriptors().unwrap() {
        let name = owner.slug;
        // The Nightmare HP change on Lacrimosa A5 is explicitly unsupported.
        let upgraded = if name == "lacrimosa" {
            "[1,2,3,4,6]"
        } else {
            "6"
        };
        for awakening in ["0", upgraded] {
            for action in ["skill", "burst"] {
                // Settle both runs at the same recovery boundary. Without the
                // wait an immediate follow-up may use an earlier cancel window.
                let prefix = format!(
                    "options stop=victory crit=fixed;
                    {name} char lvl=80/80 awakening={awakening} talent=1;
                    target hp=100000000 def=0 resist%=0 original_atk=1000; active {name};
                    {name} {action}; wait(0);"
                );
                let actual = run(&format!("{prefix} {name} {action};"));
                let label = format!("{name} A{awakening} {action}");
                let ready = u8::from(actual.report.success);
                let observed = run(&format!(
                    "{prefix} if .{name}.{action}.ready!={ready} {{let fail=1/0;}}
                     wait(.{name}.{action}.cd);"
                ));
                assert!(
                    observed.report.success,
                    "{label}: {:?} vs {:?}",
                    observed.diagnostic, actual.diagnostic
                );
                let wait = observed.occurrences.last().unwrap();
                let deadline = match &actual.report.rejected_action {
                    Some(rejected) => {
                        assert_eq!(rejected.time_us, wait.started_us, "{label}");
                        match rejected.reason {
                            GameAdmissionReason::Cooldown { until_us } => until_us,
                            _ => rejected.time_us,
                        }
                    }
                    None => {
                        assert!(actual.report.success, "{label}: {:?}", actual.diagnostic);
                        wait.started_us
                    }
                };
                assert_eq!(wait.completed_us, Some(deadline), "{label}");
            }
        }
    }
}

#[test]
fn source_support_readiness_matches_the_actual_entry_for_all_released_owners() {
    use ntesim_data::character::Element;
    let mut mismatches = Vec::new();
    for owner in ntesim_data::character::definitions()
        .iter()
        .filter(|owner| owner.released)
    {
        let name = owner.slug;
        let old = match owner.element {
            Element::Chaos => "sakiri",
            Element::Incantation | Element::Cosmos => "mint",
            Element::Nature | Element::Lakshana => "zero",
            Element::Psyche => "daffodil",
        };
        let source = format!(
            "options stop=victory crit=fixed;
            {old} char lvl=80/80 awakening=0 talent=1 start_cycle=100;
            {name} char lvl=80/80 awakening=0 talent=1,1,1,8;
            target hp=100000000 def=0 resist%=0 original_atk=1000;
            target hp=100000000 def=0 resist%=0 original_atk=1000; active {old};
            wait(.{name}.support.ready/1000000);
            {name} swap[target=t1];"
        );
        let observed = run(&source);
        assert!(
            observed.report.success && observed.report.execution_completed,
            "{name}: {:?}",
            observed.diagnostic
        );
        let query = &observed.occurrences[0];
        let ready = query.completed_us.unwrap() - query.started_us == 1;
        let dispatched = observed.report.action_metadata_ledger.iter().any(|entry| {
            entry.actor_index == 1
                && observed
                    .report
                    .action_metadata(entry)
                    .unwrap()
                    .action
                    .input_role
                    == Some(crate::simulation::metadata::InputActionRole::Qte)
        });
        let ability =
            crate::simulation::talents::qte_ability(&format!("character:{}", owner.native_id))
                .unwrap();
        let delivered = observed
            .report
            .hit_receipts
            .iter()
            .any(|hit| observed.report.hit_metadata(hit).unwrap().action.ability_id == ability);
        if !ready || !dispatched || !delivered {
            mismatches.push(format!(
                "{name}: ready={ready}, dispatched={dispatched}, delivered={delivered}"
            ));
        }
        assert_eq!(
            observed
                .request
                .aim_targets
                .values()
                .copied()
                .collect::<Vec<_>>(),
            vec![1]
        );
        super::assert_native_replay(&observed);
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

#[test]
fn readiness_keeps_native_packet_mode_guards_without_recovery_or_field_mutation() {
    let source = "options duration=1 crit=fixed;
        fadia char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active fadia;
        if 0 {fadia skill;}";
    let initial = run(source);
    let mut state = crate::simulation::state::GameSimulatorState::new(&initial.request);
    // Internal settled-state fixture; source combat transitions remain Q4-L5.
    state.actors[0].locked_until_us = 1_000_000;
    let inspect = |state: &crate::simulation::state::GameSimulatorState| {
        crate::simulation::availability::ability(
            &initial.request,
            state,
            0,
            "GA_Fadia_Skill",
            "GE_Player_Fadia_Skill1_Damage",
            0,
        )
        .ready
    };
    assert!(
        inspect(&state),
        "readiness does not waive the later recovery admission"
    );
    state.actors[0].character.fadia_mut().unwrap().out_of_combat = true;
    assert!(
        !inspect(&state),
        "the owner's packet admission still applies"
    );
    assert_eq!(state.actors[0].locked_until_us, 1_000_000);
    assert_eq!(state.current_time_us, 0);
}

#[test]
fn source_fadia_skill_and_chiz_burst_initialize_their_existing_owner_dependencies() {
    for (name, action) in [("fadia", "skill"), ("chiz", "burst")] {
        let result = run(&format!(
            "options stop=victory crit=fixed;
            {name} char lvl=80/80 awakening=0 talent=1;
            target hp=100000000 def=0 resist%=0; active {name};
            if .{name}.{action}.ready {{{name} {action};}} else {{let assertion_failure=1/0;}}"
        ));
        assert!(
            result.report.success && result.report.execution_completed,
            "{name}: {:?}",
            result.diagnostic
        );
        assert!(result.report.hits_settled > 0);
        let replay =
            crate::simulation::run_game_scenario_report(&result.request, &Default::default())
                .unwrap();
        let actual = serde_json::to_value(&result.report).unwrap();
        let replay = serde_json::to_value(replay).unwrap();
        for (key, value) in actual.as_object().unwrap() {
            assert!(value == &replay[key], "{name} replay field {key}");
        }
    }
}

#[test]
fn relaxed_retries_cooldown_skips_shortages_and_preserves_replay() {
    let source = format!("{PREFIX} mint swap; mint burst; mint skill; mint skill; mint attack;");
    let strict = run(&source);
    assert!(!strict.report.success);
    assert!(strict.report.rotation_warnings.is_empty());
    let result = run(&source.replace("options ", "options strict=false "));
    assert!(result.report.success, "{:?}", result.diagnostic);
    use crate::simulation::RotationWarningKind::*;
    let blocks = &result.report.rotation_blocks;
    assert_eq!(blocks.len(), 3);
    assert_eq!(blocks[0].category, RedundantSwap);
    assert_eq!(blocks[1].category, InsufficientEnergy);
    assert!(blocks[0].skipped && blocks[1].skipped);
    assert_eq!(blocks[2].category, SkillCooldown);
    assert_eq!(blocks[2].time_us + blocks[2].wait_us, 6_182_791);
    assert!(result.report.rejected_action.is_none());
    super::assert_native_replay(&result);
}

#[test]
fn relaxed_skill_wait_follows_objurgate_cooldown_reduction() {
    for (awakening, cooldown) in [(0, 14_000_000), (1, 10_000_000)] {
        let result = run(&format!(
            "options stop=victory strict=false;
             baicang char lvl=80/80 awakening={awakening} talent=8 start_energy=120;
             target hp=1000000000 lvl=80 resist%=0.2; active baicang;
             baicang attack, attack[hold=200ms], skill, burst, skill;"
        ));
        assert!(result.report.success, "{:?}", result.diagnostic);
        let [block] = result.report.rotation_blocks.as_slice() else {
            panic!("expected one Skill cooldown wait")
        };
        // Such Crime stores Objurgate. Burst releases it, then A1 takes
        // four World seconds off the running timer during the wait.
        let first = result.request.actions[2].timestamp_us();
        let paused = result.report.absolute_elapsed_us - result.report.relative_elapsed_us;
        let expected = first + paused + cooldown;
        assert_eq!(block.time_us + block.wait_us, expected);
        assert_eq!(
            result.request.actions.last().unwrap().timestamp_us(),
            expected
        );
        super::assert_native_replay(&result);
    }
}

#[test]
fn relaxed_exact_switch_leaves_the_following_burst_on_automatic_timing() {
    let program = super::support::prepare_source(
        "options stop=victory strict=false input_delay=40ms swap_delay=200ms;
         nanally char lvl=80/80 awakening=0 talent=8;
         sakiri char lvl=80/80 awakening=6 talent=8 start_energy=119;
         target hp=1000000000 lvl=80 resist%=0.2; active nanally;
         nanally skill; sakiri burst[after=250ms];",
    );
    let result = program.run(42).unwrap();
    assert!(result.report.success, "{:?}", result.diagnostic);
    let [block] = result.report.rotation_blocks.as_slice() else {
        panic!("expected a wait for Nanally's pending hit")
    };
    assert_eq!(result.request.actions[1].timestamp_us(), 250_000);
    assert_eq!((block.time_us, block.wait_us), (290_000, 207_363));
    assert_eq!(result.request.actions[3].timestamp_us(), 497_363);
    super::assert_native_replay(&result);
    assert!(program.flatten(42, false).unwrap().verification.success);
}

#[test]
fn relaxed_owner_energy_and_stance_use_the_visible_gauge() {
    use crate::simulation::RotationWarningKind::*;
    for (actor, energy, actions, kind) in [
        ("hotori", 119, "burst", InsufficientEnergy),
        ("hotori", 60, "skill", InsufficientEnergy),
        ("shinku", 0, "burst, attack", InsufficientEnergy),
        ("shinku", 60, "burst, skill, attack", InsufficientResources),
        ("blackbird", 100, "burst, skill, attack", SkillUnavailable),
    ] {
        let result = run(&format!(
            "options strict=false stop=victory; {actor} char lvl=80/80 awakening=0 talent=8 start_energy={energy}; target hp=1000000000 def=0 resist%=0; active {actor}; {actor} {actions};"
        ));
        assert!(result.report.success, "{actor} {:?}", result.diagnostic);
        let blocks = &result.report.rotation_blocks;
        assert_eq!(
            blocks.len(),
            if actor == "blackbird" { 2 } else { 1 },
            "{actor} {blocks:?}"
        );
        if actor == "blackbird" {
            assert_eq!(blocks[1].category, InputRecovery);
        }
        assert_eq!(blocks[0].category, kind);
        if actor == "hotori" {
            assert_eq!(blocks[0].wait_us, if energy == 60 { 1 } else { 166_667 });
        } else {
            assert!(blocks[0].skipped);
        }
        super::assert_native_replay(&result);
    }
}

#[test]
fn relaxed_custom_energy_wait_includes_pending_charge() {
    let prefix = "options stop=victory iteration=1 crit=fixed strict=false;
        mint char lvl=80/80 awakening=0 talent=1 start_cycle=100;
        hotori char lvl=80/80 awakening=0 talent=1 start_cycle=100 start_energy=60;
        hathor char lvl=80/80 awakening=0 talent=1 start_cycle=100;
        target hp=100000000 def=0 resist%=0; active mint;
        hotori swap; wait(1); hathor swap; wait(1);";
    let result = run(&format!("{prefix} hotori burst;"));
    assert!(result.report.success, "{:?}", result.diagnostic);
    // At 7.25s a pending Charge grants 10 Timepiece. Passive gain covers
    // the remaining 50 at 6/s, rounding up to the first whole microsecond.
    let [block] = result.report.rotation_blocks.as_slice() else {
        panic!("expected one energy wait")
    };
    assert_eq!(block.time_us + block.wait_us, 8_333_334);
    super::assert_native_replay(&result);
}

#[test]
fn relaxed_recovery_tracks_the_early_end_of_a_stamina_limited_hold() {
    let prefix = PREFIX.replace("options ", "options strict=false stamina_capacity=100 initial_stamina=0 stamina_use_efficiency%=1 stamina_recovery_rate=5 ");
    let result = run(&format!("{prefix} mint attack[hold=7s], burst, dash;"));
    assert!(result.report.success, "{:?}", result.diagnostic);
    let baseline = run(&format!("{prefix} mint attack[hold=7s], dash;"));
    let last = |run: &crate::simulation::SourceScenarioReport| {
        run.request.actions.last().unwrap().timestamp_us()
    };
    assert_eq!(last(&result), last(&baseline));
    assert_eq!(
        result.report.rotation_blocks[1].time_us + result.report.rotation_blocks[1].wait_us,
        3_147_871
    );
    super::assert_native_replay(&result);
}

#[test]
fn relaxed_waits_respect_the_clock_horizon_and_explicit_presses() {
    use crate::simulation::RotationWarningKind::*;
    let prefix = PREFIX.replace("options ", "options strict=false ");
    let switched = run(&format!("{prefix} zero swap; mint attack;"));
    assert!(switched.report.success, "{:?}", switched.diagnostic);
    let swap = &switched.report.rotation_blocks[0];
    assert_eq!((swap.category, swap.wait_us), (SwapCooldown, 900_000));
    super::assert_native_replay(&switched);
    let paid = run(&format!("{} mint dash, dash;",prefix.replace("stop=victory",
        "stop=victory stamina_capacity=100 initial_stamina=5 stamina_use_efficiency%=1 stamina_recovery_rate=10")));
    assert!(paid.report.success, "{:?}", paid.diagnostic);
    let stamina = &paid.report.rotation_blocks[0];
    assert_eq!(
        (stamina.category, stamina.wait_us),
        (InsufficientStamina, 1_000_000)
    );
    super::assert_native_replay(&paid);
    let exact = run(&format!("{prefix} mint attack, burst[after=0ms];"));
    assert!(!exact.report.success);
    assert!(exact.report.rotation_warnings.is_empty());
    let clipped = run(&format!(
        "{} mint skill, skill;",
        prefix.replace("stop=victory", "duration=3")
    ));
    assert!(clipped.report.success, "{:?}", clipped.diagnostic);
    assert_eq!(clipped.report.relative_elapsed_us, 3_000_000);
    assert_eq!(clipped.report.rotation_blocks.len(), 1);
    super::assert_native_replay(&clipped);
    let short = run(&format!(
        "{} mint burst;",
        prefix.replace("stop=victory", "duration=3")
    ));
    assert!(!short.report.success);
    assert_eq!(short.report.rotation_blocks.len(), 1);
}

#[test]
fn crit_overcap_relaxed_random_only_and_replay() {
    let source = format!("{PREFIX} mint add stats cr%=1.05; mint skill; wait(2);");
    assert!(
        crate::simulation::PreparedSourceScenario::new(
            &source,
            Default::default(),
            &Default::default()
        )
        .is_err()
    );
    let relaxed = source.replace("options ", "options strict=false ");
    let result = run(&relaxed);
    let report = &result.report;
    assert!(report.success, "{:?}", result.diagnostic);
    let stats = report.crit_overcap[0];
    assert!(stats.eligible_hits > 0);
    assert_eq!(stats.over_hits, stats.eligible_hits);
    assert_eq!(stats.over_damage as f64, report.total_damage_dealt);
    assert!(
        report
            .hit_receipts
            .iter()
            .all(|h| h.critical && h.crit_sample.is_none())
    );
    let replay =
        crate::simulation::run_game_scenario_report(&result.request, &Default::default()).unwrap();
    assert_eq!(replay.crit_overcap, report.crit_overcap);
    assert!(
        run(&relaxed.replace("crit=random", "crit=fixed"))
            .report
            .crit_overcap
            .is_empty()
    );
    assert!(
        run(&source.replace("1.05", "0.5"))
            .report
            .crit_overcap
            .is_empty()
    );
}
