use crate::simulation::{ExactFraction, PreparedSourceScenario, SourceScenarioReport};

const PREFIX: &str = "options stop=victory iteration=1 crit=random;
    mint char lvl=80/80 awakening=0 talent=1 start_energy=0 start_hp=1000;
    zero char lvl=80/80 awakening=0 talent=1 start_energy=7 start_hp=1000;
    target hp=100000000 def=0 resist%=0; active mint;";

use crate::simulation::tests::support::run_source as run;

#[test]
fn source_set_cycle_energy_overwrites_start_cycle_and_funds_a_real_switch() {
    let result = run("options stop=victory crit=fixed;
        mint char lvl=80/80 awakening=[] talent=1 start_energy=0;
        zero char lvl=80/80 awakening=[] talent=1 start_cycle=40;
        target hp=100000000 def=0 resist%=0; active mint;
        if .zero.res.cycle!=40 || .mint.res.cycle!=0 {let fail=1/0;}
        set zero.res.cycle = 0;
        if .zero.res.cycle!=0 {let fail=1/0;}
        let full=100;
        set zero.res.cycle = full;
        if .zero.res.cycle!=100 || .zero.onfield {let fail=1/0;}
        zero swap;
        wait(2);
        mint swap;
        if .zero.res.cycle!=0 {let fail=1/0;}
        mint skill;
        set mint.res.cycle = 7;
        if .mint.res.cycle!=7 {let fail=1/0;}");
    assert!(result.report.success, "{:?}", result.diagnostic);
    assert_eq!(result.occurrences[0].completed_us, Some(0));
    let cycle = result.report.final_actor_states[1].cycle.as_ref().unwrap();
    assert_eq!(
        (cycle.initial, cycle.granted, cycle.spent, cycle.current),
        (40, 100, 140, 0)
    );
    assert!(cycle.conserved);
    let mint_cycle = result.report.final_actor_states[0].cycle.as_ref().unwrap();
    assert_eq!(mint_cycle.current, 7);
    assert!(mint_cycle.conserved && mint_cycle.carry.is_zero());
    assert!(result.report.trace.iter().any(|event| {
        event.event_kind == "packet_cycle_grant"
            && event.from_actor == Some(0)
            && event
                .data
                .as_ref()
                .and_then(|data| data.exact_carry.as_deref())
                .is_some_and(|carry| !carry.is_zero())
    }));
    assert!(
        result
            .report
            .trace
            .iter()
            .any(|event| event.event_kind == "reaction_blossom_created")
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_set_cycle_energy_rejects_invalid_values_and_missing_characters() {
    for (input, diagnostic) in [
        ("set son_of_the_sky.res.cycle = 0;", "in the party"),
        ("set zero.res.cycle = -1;", "nonnegative"),
        ("set zero.res.cycle = 1/2;", "integer"),
    ] {
        let source = format!("{PREFIX} {input}");
        let errors = PreparedSourceScenario::new(&source, Default::default(), &Default::default())
            .err()
            .unwrap();
        assert!(errors[0].message.contains(diagnostic), "{errors:?}");
    }
    let result = run(&format!("{PREFIX} set zero.res.cycle = 101;"));
    assert!(!result.report.success);
    assert!(
        result
            .diagnostic
            .as_ref()
            .unwrap()
            .message
            .contains("0 through 100")
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_zero_skill_funds_two_real_blossoms_with_authored_intensity() {
    for initial in [0, 100] {
        let source = format!(
            "options duration=32 iteration=1 crit=random;
            zero char lvl=80/80 awakening=0 talent=8 start_cycle={initial};
            zero add stats ci=100.25; zero add stats ci=247.75;
            mint char lvl=80/80 awakening=0 talent=8;
            target lvl=80 hp=100000000 def=0 resist%=0;
            active zero;
            repeat 2 {{
                wait_until(.time + .zero.skill.cd);
                zero skill;
                if .zero.res.cycle!=100 {{let assertion_failure=1/0;}}
                mint swap;
                if .zero.res.cycle {{let assertion_failure=1/0;}}
                zero swap;
            }}
            wait_until(32);"
        );
        let result = run(&source);
        assert!(result.report.execution_completed, "{:?}", result.diagnostic);
        let report = serde_json::to_value(&result.report).unwrap();
        let cycle = &report["final_actor_states"][0]["cycle"];
        assert_eq!(cycle["spent"], 200);
        assert_eq!(cycle["granted"], 200 - initial);
        assert_eq!(cycle["current"], 0);
        assert_eq!(cycle["overflow"], 0);
        assert_eq!(cycle["conserved"], true);
        assert_eq!(
            report["trace"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|event| event["event_kind"] == "reaction_blossom_created")
                .count(),
            2
        );
        // Level80 Blossom base9000 * (1+348/600), with no DEF/RES mitigation.
        let pistils: Vec<_> = report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == "ntesim.reaction.blossom")
            .collect();
        assert_eq!(pistils.len(), 10);
        assert!(
            pistils
                .iter()
                .all(|hit| hit["damage"] == "14220/1" && hit["actor_index"] == 0)
        );
        super::assert_native_replay(&result);
    }
}

#[test]
fn source_zero_r6_buffs_party_on_qualified_support_and_expires_on_time() {
    let simulate = |nodes| {
        run(&format!(
            "options stop=victory iteration=1 crit=fixed;
        zero char lvl=80/80 awakening={nodes} talent=1 start_cycle=100;
        mint char lvl=80/80 awakening=0 talent=1 start_cycle=100;
        mint add stats ci=600;
        target hp=100000000 def=0 resist%=0; active zero;
        mint swap; mint attack;
        wait_until(10); zero swap;
        wait_until(15); mint swap; mint attack;
        wait_until(20); mint attack;
        wait_until(30); mint attack;"
        ))
    };
    let active = simulate("6");
    let locked = simulate("[6]");
    for result in [&active, &locked] {
        assert!(result.report.execution_completed, "{:?}", result.diagnostic);
        assert_eq!(
            result.report.final_actor_states[0]
                .cycle
                .as_ref()
                .unwrap()
                .spent,
            100
        );
        assert_eq!(
            result.report.final_actor_states[1]
                .cycle
                .as_ref()
                .unwrap()
                .spent,
            100
        );
        super::assert_native_replay(result);
    }
    let grants: Vec<_> = active
        .report
        .trace
        .iter()
        .filter(|event| event.event_kind == "zero_cosmos_cycle_atk")
        .collect();
    assert_eq!(grants.len(), 1);
    assert_eq!(grants[0].time_us, 10_000_000);
    assert_eq!(grants[0].from_actor, Some(0));
    assert!(
        locked
            .report
            .trace
            .iter()
            .all(|event| event.event_kind != "zero_cosmos_cycle_atk")
    );
    let hits = |result: &SourceScenarioReport| {
        result
            .report
            .hit_receipts
            .iter()
            .filter(|hit| {
                hit.actor_index == 1
                    && result
                        .report
                        .hit_metadata(hit)
                        .unwrap()
                        .packet
                        .damage_effect_id
                        .starts_with("GE_Player_Mint_Melee")
            })
            .map(|hit| (hit.time_us, hit.non_crit_damage))
            .collect::<Vec<_>>()
    };
    let boosted = hits(&active);
    let baseline = hits(&locked);
    assert_eq!(boosted.len(), 8);
    assert_eq!(baseline.len(), 8);
    let mint = &active.request.actors[1].static_stats;
    let baseline_atk = crate::simulation::ExactFraction::from_ratio(mint.atk).unwrap();
    let multiplier = baseline_atk
        .add(crate::simulation::ExactFraction::new(u128::from(mint.base_atk) * 3, 25).unwrap())
        .unwrap()
        .try_div(baseline_atk)
        .unwrap();
    assert_eq!(
        boosted
            .iter()
            .filter(|(time, _)| (10_000_000..30_000_000).contains(time))
            .count(),
        4
    );
    for ((time, damage), (control_time, control_damage)) in boosted.into_iter().zip(baseline) {
        assert_eq!(time, control_time);
        assert_eq!(
            damage,
            if (10_000_000..30_000_000).contains(&time) {
                control_damage.mul(multiplier).unwrap()
            } else {
                control_damage
            }
        );
    }
}

#[test]
fn source_named_vitals_energy_and_field_queries_return_exact_native_values() {
    let source = format!(
        "{PREFIX}
        wait(.mint.hp/1000000);
        wait(.mint.hpmax/1000000);
        wait(.mint.hpratio*.mint.hpmax/1000000);
        wait(.zero.energy/1000000);
        wait(.zero.energymax/1000000);
        wait(.mint.onfield);
        wait(.zero.onfield);"
    );
    let result = run(&source);
    assert!(result.report.execution_completed, "{:?}", result.diagnostic);
    let durations = result
        .occurrences
        .iter()
        .map(|occurrence| occurrence.completed_us.unwrap() - occurrence.started_us)
        .collect::<Vec<_>>();
    assert_eq!(
        durations,
        vec![
            1000,
            result.request.actors[0].initial_hp_max,
            1000,
            7,
            result.request.actors[1].energy_capacity,
            1_000_000,
            0
        ]
    );
    assert_eq!(result.report.total_events_processed, 0);
}

#[test]
fn source_named_queries_see_equal_time_damage_off_field_and_implicit_switches() {
    let source = format!(
        "{PREFIX}
        incoming mint at=1 damage=100;
        incoming zero at=1 damage=200;
        wait_until(1);
        if .mint.hp==900 && .zero.hp==800 && .mint.onfield && !.zero.onfield {{wait(0.1);}}
        else {{let assertion_failure=1/0;}}
        zero attack;
        if .zero.onfield && !.mint.onfield && .zero.energy==.actor.energy
            && .zero.energy>7 && .mint.hp==900 {{wait(0);}}
        else {{let assertion_failure=1/0;}}"
    );
    let result = run(&source);
    assert!(result.report.execution_completed, "{:?}", result.diagnostic);
    assert_eq!(result.occurrences[1].completed_us, Some(1_100_000));
    assert_eq!(
        result
            .request
            .actions
            .iter()
            .filter(|action| matches!(
                action,
                crate::simulation::GameActionCommand::InvokeAbility { .. }
            ))
            .count(),
        1
    );
    assert_eq!(
        result
            .request
            .actions
            .iter()
            .filter(|action| matches!(
                action,
                crate::simulation::GameActionCommand::SwitchActor { .. }
            ))
            .count(),
        1
    );
}

#[test]
fn source_named_queries_do_not_draw_rng_and_unknown_visited_names_diagnose() {
    let baseline = run(&format!("{PREFIX} mint attack; zero attack;"));
    let observed = run(&format!(
        "{PREFIX}
        if .mint.hp==1000 && .zero.energy==7 {{wait(0);}}
        mint attack;
        if .mint.hpratio*.mint.hpmax==1000 {{wait(0);}}
        zero attack;"
    ));
    assert!(
        observed.report.execution_completed,
        "{:?}",
        observed.diagnostic
    );
    assert_eq!(observed.report.rng, baseline.report.rng);
    let outcomes = |result: &SourceScenarioReport| {
        serde_json::to_value(
            result
                .report
                .hit_receipts
                .iter()
                .map(|hit| {
                    (
                        hit.time_us,
                        hit.actor_index,
                        hit.target_index,
                        hit.damage,
                        hit.critical,
                        &hit.crit_sample,
                    )
                })
                .collect::<Vec<_>>(),
        )
        .unwrap()
    };
    assert_eq!(outcomes(&observed), outcomes(&baseline));
    for field in [".ghost.hp", ".mint.unknown"] {
        let result = run(&format!("{PREFIX} wait({field}); mint attack;"));
        assert!(!result.report.success);
        assert!(result.request.actions.is_empty());
        let diagnostic = result.diagnostic.unwrap();
        assert!(diagnostic.message.contains(field));
        assert!(diagnostic.loc.length > 0);
    }
    let skipped = run(&format!(
        "{PREFIX} if 0 && .ghost.hp {{let assertion_failure=1/0;}} mint attack;"
    ));
    assert!(skipped.report.execution_completed);
}

#[test]
fn source_hpmax_query_reads_dynamic_set_stacks_and_equal_time_expiry() {
    let result = run("options stop=victory crit=fixed;
        mint char lvl=80/80 awakening=0 talent=1 start_hp=1000;
        mint add cartridge=tinybigadventure count=4;
        target hp=100000000 def=0 resist%=0;
        incoming mint at=1 damage=100; active mint;
        let initial=.mint.hpmax;
        wait_until(1);
        wait(.mint.hpmax/1000000);
        wait(.mint.hp/1000000);
        wait_until(11);
        wait(.mint.hpmax/1000000);
        if .mint.hpmax!=initial {let assertion_failure=1/0;}");
    assert!(result.report.execution_completed, "{:?}", result.diagnostic);
    let base = result.request.actors[0].static_stats.base_hp.unwrap();
    // Static 2pc +10% and one dynamic +4% share the base-HP zone; each
    // effective maximum rounds once. It is not initial MaxHP * 1.04.
    let initial = (base * 110 + 50) / 100;
    let stacked = (base * 114 + 50) / 100;
    assert_eq!(result.request.actors[0].initial_hp_max, initial);
    let duration = |index: usize| {
        let occurrence = &result.occurrences[index];
        occurrence.completed_us.unwrap() - occurrence.started_us
    };
    assert_eq!(duration(1), stacked);
    assert_eq!(duration(2), 900);
    assert_eq!(duration(4), initial);
}

#[test]
fn source_team_stamina_reads_exact_continuing_account_and_recovery_boundaries() {
    let prefix = "options stop=victory crit=random stamina_capacity=40 initial_stamina=30
        stamina_use_efficiency%=1 stamina_recovery_rate=5;
        nanally char lvl=80/80 awakening=0 talent=1;
        mint char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active nanally;";
    let actions = "nanally dash; wait(0.4); nanally dash;
        wait_until(2.9); wait_until(3); mint swap;
        wait_until(6); mint dash; wait_until(8); wait_until(8.1);
        wait_until(12); mint attack;";
    let baseline = run(&format!("{prefix} {actions}"));
    let observed = run(&format!(
        "{prefix}
        if .team.stamina!=30 || .team.staminamax!=40 {{let assertion_failure=1/0;}}
        nanally dash; if .team.stamina!=15 {{let assertion_failure=1/0;}}
        wait(0.4); nanally dash; if .team.stamina!=0 {{let assertion_failure=1/0;}}
        wait_until(2.9); if .team.stamina!=0 {{let assertion_failure=1/0;}}
        wait_until(3); if .team.stamina!=0.5 {{let assertion_failure=1/0;}}
        mint swap; wait_until(6);
        if .team.stamina!=15.5 || .team.staminamax!=40 {{let assertion_failure=1/0;}}
        mint dash; if .team.stamina!=0.5 {{let assertion_failure=1/0;}}
        wait_until(8); if .team.stamina!=0.5 {{let assertion_failure=1/0;}}
        wait_until(8.1); if .team.stamina!=1 {{let assertion_failure=1/0;}}
        wait_until(12); if .team.stamina!=20.5 {{let assertion_failure=1/0;}}
        mint attack;"
    ));
    assert!(
        observed.report.success && observed.report.execution_completed,
        "{:?}",
        observed.diagnostic
    );
    // Queries introduce neither RNG draws nor resource settlement/events.
    super::assert_same_combat(&observed.report, &baseline.report);
    super::assert_native_replay(&observed);
}

#[test]
fn source_team_stamina_requires_profile_and_preserves_fractional_or_zero_accounts() {
    for field in ["stamina", "staminamax"] {
        let result = run(&format!("{PREFIX} wait(.team.{field}); mint attack;"));
        assert!(!result.report.success);
        assert!(result.request.actions.is_empty());
        let diagnostic = result.diagnostic.unwrap();
        assert!(
            diagnostic
                .message
                .contains("Missing combat stamina profile")
        );
        assert!(diagnostic.message.contains(field));
        assert!(diagnostic.loc.length > 0);
    }
    for initial in ["0", "0.125"] {
        let result = run(&format!(
            "options stop=victory crit=fixed stamina_capacity=40.25
            initial_stamina={initial} stamina_use_efficiency%=0.5 stamina_recovery_rate=0;
            mint char lvl=80/80 awakening=0 talent=1;
            target hp=100000000 def=0 resist%=0; active mint;
            if .team.stamina!={initial} || .team.staminamax!=40.25 {{let assertion_failure=1/0;}}
            wait_until(600);
            if .team.stamina!={initial} || .team.staminamax!=40.25 {{let assertion_failure=1/0;}}"
        ));
        assert!(
            result.report.success && result.report.execution_completed,
            "{:?}",
            result.diagnostic
        );
        assert_eq!(result.report.total_events_processed, 0);
        super::assert_native_replay(&result);
    }
    let skipped = run(&format!(
        "{PREFIX} if 0 && .team.stamina {{let assertion_failure=1/0;}} mint attack;"
    ));
    assert!(skipped.report.success && skipped.report.execution_completed);
}

#[test]
fn source_aiming_queries_follow_native_toggles_dash_skill_and_field_exit() {
    for owner in ["adler", "nanally", "jiuyuan"] {
        let result = run(&format!(
            "options stop=victory crit=random;
            {owner} char lvl=80/80 awakening=0 talent=1;
            mint char lvl=80/80 awakening=0 talent=1;
            target hp=100000000 def=0 resist%=0; active {owner};
            if .{owner}.aiming.active {{let assertion_failure=1/0;}}
            {owner} special;
            if !.{owner}.aiming.active {{let assertion_failure=1/0;}}
            {owner} attack;
            if !.{owner}.aiming.active {{let assertion_failure=1/0;}}
            {owner} special;
            if .{owner}.aiming.active {{let assertion_failure=1/0;}}
            {owner} special; {owner} dash;
            if .{owner}.aiming.active {{let assertion_failure=1/0;}}
            {owner} special; {owner} skill;
            if .{owner}.aiming.active {{let assertion_failure=1/0;}}
            wait_until(20); {owner} special; mint attack;
            if .{owner}.aiming.active || .{owner}.onfield {{let assertion_failure=1/0;}}"
        ));
        assert!(
            result.report.success && result.report.execution_completed,
            "{owner}: {:?}; {:?}",
            result.diagnostic,
            result.report.halt_diagnostic
        );
        super::assert_native_replay(&result);
    }
    let unknown = run(&format!("{PREFIX} wait(.mint.aiming.active);"));
    assert!(!unknown.report.success);
    assert!(
        unknown
            .diagnostic
            .unwrap()
            .message
            .contains("Unknown state 'aiming'")
    );
}

#[test]
fn source_aim_exit_can_cancel_nanallys_last_shot_before_it_fires() {
    for (owner, finish, hits) in [
        ("nanally", "", 2),
        ("nanally", "wait(0);", 3),
        ("elyms", "", 3),
    ] {
        let result = run(&format!(
            "options stop=victory;
            {owner} char lvl=80/80 awakening=[] talent=8;
            target lvl=80 hp=100000000 resist%=0.2; active {owner};
            {owner} special;
            if .{owner}.aiming.active {{ {owner} attack:3; }}
            {finish} {owner} special;"
        ));
        assert!(result.report.success, "{:?}", result.diagnostic);
        assert_eq!(result.report.hits_settled, hits);
        assert_eq!(result.report.final_actor_states[0].attack_mode, "normal");
        super::assert_native_replay(&result);
    }
}

#[test]
fn source_lacrimosa_form_queries_preserve_native_mode_across_switches_and_two_cycles() {
    let result = run("options stop=victory crit=random;
        lacrimosa char lvl=80/80 awakening=0 talent=1;
        mint char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active lacrimosa;
        for let i=0; i<2; i=i+1 {
            if !.lacrimosa.ranged.active || .lacrimosa.melee.active {let assertion_failure=1/0;}
            lacrimosa special;
            if .lacrimosa.ranged.active || !.lacrimosa.melee.active {let assertion_failure=1/0;}
            mint attack;
            if .lacrimosa.ranged.active || !.lacrimosa.melee.active || .lacrimosa.onfield {let assertion_failure=1/0;}
            delay(110ms); lacrimosa attack;
            if !.lacrimosa.melee.active {let assertion_failure=1/0;}
            lacrimosa special;
            if !.lacrimosa.ranged.active || .lacrimosa.melee.active {let assertion_failure=1/0;}
            wait(2);
        }");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_nanally_states_follow_two_continuing_cast_cycles_without_free_burst_damage() {
    let result = run("options stop=victory crit=random;
        nanally char lvl=80/80 awakening=0 talent=1 start_energy=100;
        nanally add stats ce%=1;
        target hp=100000000 def=0 resist%=0; active nanally;
        if .nanally.authority.active || .nanally.underboss.active
            || .nanally.mods.authority!=0 || .nanally.mods.underboss!=0 {let assertion_failure=1/0;}
        for let cycle=0; cycle<2; cycle=cycle+1 {
            while .time<cycle*22 {wait(cycle*22-.time);} nanally skill;
            if !.nanally.authority.active || .nanally.mods.authority!=cycle*22+12.429917-.time {let assertion_failure=1/0;}
            while .time<cycle*22+2 {wait(cycle*22+2-.time);} nanally burst;
            if !.nanally.underboss.active || .nanally.mods.underboss!=cycle*22+8-.time {let assertion_failure=1/0;}
            repeat 15 {nanally attack; wait(0);} while .time<cycle*22+21 {wait(cycle*22+21-.time);}
            if .nanally.authority.active || .nanally.underboss.active
                || .nanally.mods.authority!=0 || .nanally.mods.underboss!=0 {let assertion_failure=1/0;}
        }");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    // Per cycle:42 Normal,5 Skill,7 Burst and10 Cat packets before the six-second deadline.
    assert_eq!(result.report.hits_settled, 128);
    assert!(result.report.hit_receipts.iter().all(|hit| {
        result
            .report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id
            != "GE_Player_Nanally_Cat_AirAttack_Damage"
    }));
    super::assert_native_replay(&result);
}

#[test]
fn source_adler_karma_is_persistent_and_skill_consumption_continues_across_cycles() {
    let result = run("options stop=victory crit=random;
        adler char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active adler;
        if .adler.res.karma!=0 {let assertion_failure=1/0;}
        repeat 2 {
            adler attack;
            if .adler.res.karma!=1 {let assertion_failure=1/0;}
            wait(16);
            if .adler.res.karma!=1 {let assertion_failure=1/0;}
            adler skill;
            if .adler.res.karma!=0 {let assertion_failure=1/0;}
        }");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_aurelia_reads_native_cadenza_and_crescendo_at_exact_expiry() {
    let result = run("options stop=victory crit=random;
        aurelia char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active aurelia;
        if .aurelia.mods.cadenza || .aurelia.cadenza.active
            || .aurelia.mods.crescendo || .aurelia.res.crescendo {let assertion_failure=1/0;}
        for let cycle=0; cycle<2; cycle=cycle+1 {
            wait_until(cycle*18);
            aurelia skill;
            if !.aurelia.cadenza.active || .aurelia.mods.cadenza<=0 {let assertion_failure=1/0;}
            aurelia attack:3;
            if .aurelia.res.crescendo!=3 || !.aurelia.crescendo.active {let assertion_failure=1/0;}
            wait(.aurelia.mods.crescendo);
            if .aurelia.res.crescendo || .aurelia.crescendo.active
                || .aurelia.mods.crescendo {let assertion_failure=1/0;}
            wait(.aurelia.mods.cadenza);
            if .aurelia.cadenza.active || .aurelia.mods.cadenza {let assertion_failure=1/0;}
        }");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    // The second Skill grants Cadenza at 18 + .828678 seconds.
    assert_eq!(
        result.occurrences.last().unwrap().completed_us,
        Some(30_828_678)
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_aurelia_burst_leaves_cadenza_inactive_and_projects_harmonics_at_b2() {
    for (level, expected_harmonics) in [("30/30", 0), ("40/40", 3)] {
        let result = run(&format!(
            "options stop=victory crit=fixed;
            aurelia char lvl={level} awakening=[2] talent=1 start_energy=120 start_cycle=100;
            lacrimosa char lvl=80/80 awakening=0 talent=1;
            target hp=100000000 def=0 resist%=0; active aurelia;
            aurelia burst;
            if .aurelia.cadenza.active {{let assertion_failure=1/0;}}
            wait(0.250016); lacrimosa swap; wait(8);"
        ));
        assert!(
            result.report.success && result.report.execution_completed,
            "{:?}",
            result.diagnostic
        );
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
                    == crate::characters::aurelia::harmonics::PACKET)
                .count(),
            expected_harmonics
        );
        super::assert_native_replay(&result);
    }
}

#[test]
fn source_aurelia_contact_times_split_powered_slots_and_settle_shared_resources() {
    let result = run("options stop=victory crit=fixed;
        aurelia char lvl=80/80 awakening=0 talent=1 start_energy=120;
        target hp=100000000 def=0 resist%=0 break_gauge=45 max_break_gauge=45 broken_duration=5;
        target hp=100000000 def=0 resist%=0 break_gauge=45 max_break_gauge=45 broken_duration=5;
        active aurelia; aurelia skill;
        wait_until(10.994687); repeat 4 {aurelia attack; wait(0);}
        aurelia burst;");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    let hits = &result.report.hit_receipts;
    let projectiles: Vec<_> = hits
        .iter()
        .filter(|hit| {
            result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                .contains("Mitsuki_Melee3")
        })
        .map(|hit| {
            (
                hit.time_us,
                hit.target_index,
                result
                    .report
                    .hit_metadata(hit)
                    .unwrap()
                    .packet
                    .damage_effect_id
                    .ends_with("Power_Damage"),
            )
        })
        .collect();
    assert_eq!(
        projectiles,
        [
            (12_751_628, 0, true),
            (12_751_628, 1, true),
            (12_890_798, 0, false),
            (13_061_245, 0, false),
        ]
    );
    let burst = result.request.actions.last().unwrap().timestamp_us();
    let burst_hits: Vec<_> = hits
        .iter()
        .filter(|hit| {
            result.report.hit_metadata(hit).unwrap().action.ability_id == "GA_Mitsuki_UltraSkill"
                && hit.target_index == 0
        })
        .map(|hit| {
            (
                hit.time_us - burst,
                result
                    .report
                    .hit_metadata(hit)
                    .unwrap()
                    .packet
                    .damage_effect_id
                    .ends_with("Damage2"),
            )
        })
        .collect();
    assert_eq!(
        burst_hits,
        [
            (2_491_249, false),
            (2_747_718, false),
            (2_997_487, false),
            (3_173_966, false),
            (3_338_998, false),
            (3_934_946, true),
        ]
    );
    let owner = &result.report.final_actor_states[0];
    let cycle = owner.cycle.as_ref().unwrap();
    // One Skill plus one full chain. The second recipient of a powered
    // projectile contributes its own Break but earns no extra resources.
    assert_eq!(owner.granted_energy, 20);
    assert_eq!(
        owner.charge_remainder,
        Some(ExactFraction::new(9, 10).unwrap())
    );
    assert_eq!(cycle.current, 34);
    assert_eq!(cycle.carry, ExactFraction::new(801, 1000).unwrap());
    for (target, gauge) in result.report.final_target_states.iter().zip([38400, 39138]) {
        assert_eq!(
            target.break_state.as_ref().unwrap().gauge,
            ExactFraction::new(gauge, 1000).unwrap()
        );
    }
    super::assert_native_replay(&result);
}

#[test]
fn source_aurelia_plunge_and_paid_critical_dodge_bind_secondary_packets() {
    let result = run("options stop=victory crit=fixed stamina_capacity=100 initial_stamina=100 stamina_use_efficiency%=1 stamina_recovery_rate=10;
        aurelia char lvl=80/80 awakening=[2] talent=1;
        target hp=100000000 def=0 resist%=0; active aurelia;
        aurelia plunge[airtime=0.5,height_bonus%=0.5];
        aurelia dash[critical=true];
        if !.aurelia.cadenza.active {let assertion_failure=1/0;}
        aurelia attack;");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    let hits = &result.report.hit_receipts;
    assert_eq!(hits.len(), 2);
    assert_eq!(
        result
            .report
            .hit_metadata(&hits[0])
            .unwrap()
            .packet
            .damage_effect_id,
        "GE_Player_Mitsuki_AirAttack_Damage"
    );
    assert_eq!(hits[0].time_us, 550_169);
    assert_eq!(
        hits[0].scaling_rate,
        crate::formula::Ratio {
            numerator: 39,
            denominator: 20
        }
    );
    assert_eq!(
        result
            .report
            .hit_metadata(&hits[1])
            .unwrap()
            .packet
            .damage_effect_id,
        "GE_Player_Mitsuki_PerfectEvadeAtk_Damage"
    );
    let actor = &result.report.final_actor_states[0];
    assert_eq!(actor.granted_energy, 13);
    let cycle = actor.cycle.as_ref().unwrap();
    assert_eq!(cycle.current, 21);
    assert_eq!(cycle.carry, ExactFraction::new(3, 5).unwrap());
    super::assert_native_replay(&result);
}

#[test]
fn source_adler_projects_righteous_heart_and_burst_callbacks() {
    let result = run("options stop=victory crit=fixed;
        adler char lvl=80/80 awakening=[1,5] talent=1 start_energy=120;
        target hp=100000000 def=0 resist%=0; active adler; adler burst; wait(4);");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    let trace = &result.report.trace;
    for kind in ["adler_a1_karma_grant", "adler_a5_energy_refund"] {
        let times: Vec<_> = trace
            .iter()
            .filter(|event| event.event_kind == kind)
            .map(|event| event.time_us)
            .collect();
        assert_eq!(times, [2_343_074]);
    }
    super::assert_native_replay(&result);
}

#[test]
fn source_jiuyuan_pact_uses_resonance_count_instead_of_node_six() {
    for (nodes, reductions) in [("[6]", 0), ("6", 1)] {
        let result = run(&format!(
            "options stop=victory crit=fixed;
            jiuyuan char lvl=80/80 awakening={nodes} talent=1;
            target hp=100000000 def=0 resist%=0; active jiuyuan; jiuyuan skill; wait(2);"
        ));
        assert!(
            result.report.success && result.report.execution_completed,
            "{:?}",
            result.diagnostic
        );
        let pact = result.report.final_target_states[0]
            .statuses
            .iter()
            .find(|status| status.id == "jiuyuan.rose_pact")
            .expect("Skill must apply Pact");
        assert_eq!(pact.resistance_reductions.len(), reductions);
        super::assert_native_replay(&result);
    }
}

#[test]
fn source_owner_query_names_distinguish_absent_modifiers_from_unknown_fields() {
    for (owner, field, message) in [
        ("aurelia", "mods.unknown", "Unknown timed modifier"),
        ("aurelia", "res.unknown", "Unknown resource"),
        ("aurelia", "unknown.active", "Unknown state"),
        ("adler", "mods.karma", "Unknown timed modifier"),
        ("linko", "mods.xiaozhen", "Unknown timed modifier"),
        ("linko", "res.xiaozhen_energy", "Unknown resource"),
        ("akane", "string", "Unsupported live field"),
        ("akane", "overtone", "Unsupported live field"),
        ("akane", "mode", "Unsupported live field"),
        ("elyms", "connection", "Unsupported live field"),
        ("elyms", "res.total_consumed_stacks", "Unknown resource"),
    ] {
        let result = run(&format!(
            "options duration=1 crit=random;
            {owner} char lvl=80/80 awakening=0 talent=1;
            target hp=100000000 def=0 resist%=0; active {owner};
            wait(.{owner}.{field});"
        ));
        let diagnostic = result.diagnostic.as_ref().unwrap();
        assert!(diagnostic.message.contains(message), "{diagnostic:?}");
        assert!(diagnostic.message.contains(&format!(".{owner}.{field}")));
        assert_eq!(diagnostic.loc.line, 4);
        assert!(!result.report.execution_completed);
    }
}

#[test]
fn source_adler_blessing_follows_its_living_carrier_and_expires_without_refresh() {
    for (awakening, lifetime) in [(0, 8), (6, 12)] {
        let result = run(&format!("options stop=victory crit=random;
            adler char lvl=80/80 awakening={awakening} talent=1;
            mint char lvl=80/80 awakening=0 talent=1;
            target hp=100000000 def=0 resist%=0; active adler;
            if .adler.blessing.active || .adler.mods.blessing {{let assertion_failure=1/0;}}
            for let cycle=0; cycle<2; cycle=cycle+1 {{
                wait_until(cycle*20); adler skill;
                if !.adler.blessing.active || .adler.mods.blessing!=cycle*20+{lifetime}+0.574703-.time {{let assertion_failure=1/0;}}
                delay(50ms); mint swap;
                if !.adler.blessing.active || .adler.onfield {{let assertion_failure=1/0;}}
                wait(.adler.mods.blessing);
                if .adler.blessing.active || .adler.mods.blessing {{let assertion_failure=1/0;}}
            }}"));
        assert!(
            result.report.success && result.report.execution_completed,
            "{:?}",
            result.diagnostic
        );
        assert_eq!(
            result.occurrences.last().unwrap().completed_us,
            Some((20 + lifetime) * 1_000_000 + 574_703)
        );
        super::assert_native_replay(&result);
    }
}

#[test]
fn source_adler_blessing_depletion_is_immediately_visible_off_field() {
    let result = run("options stop=victory crit=random;
        adler char lvl=80/80 awakening=0 talent=1;
        mint char lvl=80/80 awakening=0 talent=1;
        mint add stats hp=100000;
        target hp=100000000 def=0 resist%=0; active adler;
        incoming mint at=3 damage=50000;
        adler skill; wait(0); mint swap;
        if !.adler.blessing.active {let assertion_failure=1/0;}
        wait_until(3);
        if .adler.blessing.active || .adler.mods.blessing || .mint.hp==0 {let assertion_failure=1/0;}");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_adler_death_removes_the_off_field_blessing_query() {
    let result = run("options stop=victory crit=random;
        adler char lvl=80/80 awakening=0 talent=1;
        mint char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active adler;
        incoming adler at=3 damage=50000;
        adler skill; wait(0); mint swap;
        if !.adler.blessing.active {let assertion_failure=1/0;}
        wait_until(3);
        if .adler.hp || .adler.blessing.active || .adler.mods.blessing {let assertion_failure=1/0;}");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_edgar_keys_capture_at_field_spawn_and_wake_expires_in_two_cycles() {
    let result = run("options stop=victory crit=random;
        edgar char lvl=80/80 awakening=0 talent=1 start_energy=100;
        edgar add stats ce%=1;
        target hp=100000000 def=0 resist%=0; active edgar;
        if .edgar.res.keys || .edgar.mods.finnegans_wake
            || .edgar.finnegans_wake.active || .edgar.out_of_combat.active {let assertion_failure=1/0;}
        for let cycle=0; cycle<2; cycle=cycle+1 {
            edgar skill;
            if .edgar.res.keys!=1 {let assertion_failure=1/0;}
            let burst_start=.time;
            edgar burst;
            if .edgar.res.keys || !.edgar.finnegans_wake.active
                || .edgar.mods.finnegans_wake!=burst_start+11-.time {let assertion_failure=1/0;}
            while .edgar.mods.finnegans_wake>0 {wait(.edgar.mods.finnegans_wake);}
            if .edgar.finnegans_wake.active || .edgar.mods.finnegans_wake {let assertion_failure=1/0;}
            repeat 4 {edgar attack:5;}
        }");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_edgar_off_field_key_observer_is_initialized_without_an_owner_action() {
    let result = run("options stop=victory crit=random;
        edgar char lvl=80/80 awakening=1 talent=1;
        mint char lvl=80/80 awakening=0 talent=1 start_cycle=100;
        zero char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active mint;
        zero swap;
        if .edgar.res.keys!=1 || .edgar.onfield {let assertion_failure=1/0;}");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_baicang_stored_words_activate_in_two_continuing_domains() {
    let result = run(include_str!(
        "../../../../../presets/native/baicang-words.nte"
    ));
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    assert_eq!(result.request.actors[0].energy_capacity, 120);
    assert_eq!(result.report.final_actor_states[0].spent_energy, 240);
    super::assert_native_replay(&result);
}

#[test]
fn source_baicang_word_caps_and_exact_individual_expiry_remain_owner_defined() {
    for (awakening, cap) in [(0, 3), (3, 4)] {
        let result = run(&format!(
            "options stop=victory crit=random;
            baicang char lvl=80/80 awakening={awakening} talent=1;
            target hp=100000000 def=0 resist%=0; active baicang;
            repeat 3 {{baicang attack:5;}}
            if .baicang.res.words!={cap} {{let assertion_failure=1/0;}}
            wait(15);
            if .baicang.res.words {{let assertion_failure=1/0;}}"
        ));
        assert!(
            result.report.success && result.report.execution_completed,
            "{:?}",
            result.diagnostic
        );
        super::assert_native_replay(&result);
    }
    let result = run("options stop=victory crit=random;
        baicang char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active baicang;
        repeat 2 {
            baicang attack:2;
            let third_start=.time;
            baicang attack;
            if .baicang.res.words!=1 {let assertion_failure=1/0;}
            wait_until(third_start+15.166254);
            if .baicang.res.words!=1 {let assertion_failure=1/0;}
            wait(0.000001);
            if .baicang.res.words {let assertion_failure=1/0;}
        }");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    super::assert_native_replay(&result);
}

#[test]
fn baicang_domain_query_does_not_expose_an_unborn_field_as_active() {
    let owner =
        crate::characters::RuntimeState::Baicang(crate::characters::baicang::awakenings::State {
            domain_start_us: 10_000_000,
            domain_until_us: 22_000_000,
            ..Default::default()
        });
    for (now, duration) in [(9_999_999, 0), (10_000_000, 12_000_000), (22_000_000, 0)] {
        assert_eq!(owner.live_modifier_us("domain", now).unwrap(), duration);
        assert_eq!(
            owner.live_state_active("domain", now).unwrap(),
            duration > 0
        );
    }
    assert!(owner.live_modifier_us("unknown", 0).is_err());
}

#[test]
fn source_fadia_lilith_permission_expires_and_clears_on_field_exit_across_cycles() {
    let result = run("options stop=victory crit=random;
        fadia char lvl=80/80 awakening=0 talent=1 start_energy=120;
        fadia add stats ce%=1;
        mint char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active fadia;
        if .fadia.lilith.active || .fadia.mods.lilith || .fadia.out_of_combat.active {let assertion_failure=1/0;}
        for let cycle=0; cycle<2; cycle=cycle+1 {
            fadia skill;
            let burst_start=.time;
            fadia burst;
            if !.fadia.lilith.active || .fadia.mods.lilith!=burst_start+5-.time {let assertion_failure=1/0;}
            if cycle==0 {while .fadia.mods.lilith>0 {wait(.fadia.mods.lilith);}}
            else {mint swap; wait(900ms); fadia swap;}
            if .fadia.lilith.active || .fadia.mods.lilith {let assertion_failure=1/0;}
            repeat 3 {fadia attack:5;}
        }");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    assert_eq!(result.report.final_actor_states[0].spent_energy, 240);
    super::assert_native_replay(&result);
}

#[test]
fn source_fadia_burst_opens_five_second_lilith_window() {
    let source = "options stop=victory crit=random;
        fadia char lvl=80/80 awakening=0 talent=1 start_energy=120;
        target hp=100000000 def=0 resist%=0; active fadia;
        fadia burst;
        if !.fadia.lilith.active || .fadia.mods.lilith!=5 {let assertion_failure=1/0;}
        wait_until(9417365us);
        if !.fadia.lilith.active || .fadia.mods.lilith!=1us {let assertion_failure=1/0;}
        wait(1us);
        if .fadia.lilith.active || .fadia.mods.lilith {let assertion_failure=1/0;}";
    let result = run(source);
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    super::assert_native_replay(&result);

    let result = run(&format!("{source} fadia attack;"));
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    assert_eq!(
        result
            .report
            .hit_metadata(result.report.hit_receipts.last().unwrap())
            .unwrap()
            .packet
            .damage_effect_id,
        "GE_Player_Fadia_Melee1_Damage"
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_linko_mark_waits_for_a_redirect_hit_after_fadia_transfers_hp() {
    let result = run("options stop=victory crit=fixed;
        linko char lvl=80/80 awakening=[1] talent=1;
        fadia char lvl=80/80 awakening=0 talent=1;
        mint char lvl=80/80 awakening=0 talent=1;
        target hp=1000000000 def=0 resist%=0;
        incoming fadia at=10 damage=50;
        active linko; fadia swap; fadia skill; wait_until(11);
        if .linko.res.modulation {let fail=1/0;}
        mint skill;
        if .linko.res.modulation!=34 {let fail=1/0;}");
    assert!(result.report.execution_completed, "{:?}", result.diagnostic);
    assert!(result.report.hit_receipts.iter().any(|hit| {
        hit.time_us == 10_000_000
            && result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_Player_Fadia_ZhouYin_Damage"
    }));
    super::assert_native_replay(&result);
}

#[test]
fn source_linko_two_cycles_keep_battle_clock_and_off_field_marks() {
    let result = run("options stop=victory crit=random;
        linko char lvl=80/80 awakening=[1,3] talent=1 start_energy=100;
        mint char lvl=80/80 awakening=[] talent=1;
        target hp=100000000 def=0 resist%=0; active linko;
        repeat 2 {
            linko skill[sync=\"mint\"];
            if .linko.xiaozhen.active {let fail=1/0;}
            linko burst[sync=\"mint\"];
            if !.linko.oversync.active || !.linko.skill.ready {let fail=1/0;}
            mint swap;
            if !.linko.xiaozhen.active || !.linko.oversync.active {let fail=1/0;}
            wait(6);
            mint skill;
            if .linko.res.modulation!=34 {let fail=1/0;}
            linko swap;
            if .linko.mods.oversync {wait(.linko.mods.oversync);}
            if .linko.xiaozhen.active || .linko.oversync.active {let fail=1/0;}
            linko skill[sync=\"xiaozhen\"];
            if .linko.res.modulation {let fail=1/0;}
            repeat 5 {linko attack:5;}
        }");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    assert_eq!(result.report.final_actor_states[0].spent_energy, 200);
    let pulse_count = result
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
                == "GE_Xiaozhen_Skill1_Damage"
        })
        .count();
    assert_eq!(pulse_count, 2);
    super::assert_native_replay(&result);
}

#[test]
fn source_linko_defeat_clears_live_permission_and_cancels_pending_companion_pulses() {
    let result = run("options stop=victory crit=random;
        linko char lvl=80/80 awakening=[] talent=1 start_energy=100;
        mint char lvl=80/80 awakening=[] talent=1;
        target hp=100000000 def=0 resist%=0; active linko;
        incoming linko at=4 damage=100000000;
        linko burst[sync=\"mint\"]; mint swap;
        if !.linko.xiaozhen.active || !.linko.oversync.active {let fail=1/0;}
        wait(5);
        if .linko.hp || .linko.xiaozhen.active || .linko.oversync.active || .linko.mods.oversync {let fail=1/0;}
        wait_until(20);");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    assert!(result.report.hit_receipts.iter().all(|hit| {
        result
            .report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id
            != "GE_Xiaozhen_Skill1_Damage"
    }));
    super::assert_native_replay(&result);
}

#[test]
fn live_conversion_errors_point_at_the_argument_and_global_fields_keep_their_namespace() {
    for (stmt, token) in [
        ("let x=true;", "true"),
        ("let x=1; x=false;", "false"),
        ("let x=-1; wait(\nx);", "x"),
        ("let x=-1; wait_until(x);", "x"),
        ("let x=1/2; wait_for_energy(x);", "x"),
        ("let x=2; mint dash[critical=x];", "x"),
        ("let x=0; mint plunge[airtime=x,height_bonus%=0];", "x"),
        ("wait(.target.hps);", ".target.hps"),
        ("wait(.team.staminaa);", ".team.staminaa"),
        ("wait(.actor.energ);", ".actor.energ"),
    ] {
        let source = format!("{PREFIX}\r\n# 😀\r{stmt}");
        let error = run(&source).diagnostic.unwrap();
        assert_eq!(
            error.loc.offset,
            source[..source.rfind(token).unwrap()]
                .encode_utf16()
                .count(),
            "{stmt}: {error:?}"
        );
        assert_eq!(error.loc.length, token.len(), "{stmt}: {error:?}");
        if token.starts_with('.') {
            assert_eq!(error.message, format!("Unsupported live field {token}."));
        }
    }
}
