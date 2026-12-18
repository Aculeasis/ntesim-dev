mod burst;
mod inputs;
mod periodic;

use super::*;
use serde_json::{Value, json};

#[path = "zankou_skill_aoe.rs"]
mod aoe;

fn request(normal: u32, skill: u32, duration: u64, rotation: &str) -> GameScenarioRequest {
    let energy = if rotation.contains("burst") { 120 } else { 0 };
    let source = format!(
        "options stop=victory crit=fixed;
        zankou char lvl=80/80 awakening=0 talent={normal},{skill},1 qte={skill} start_energy={energy};
        mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        target hp=100000000 def=0 resist%=0; target hp=100000000 def=0 resist%=0;
        active zankou; {rotation}"
    );
    let response = crate::simulation::run_source(
        &crate::dsl::compiler::SourceRequest {
            source,
            limits: Default::default(),
        },
        &Default::default(),
    )
    .unwrap();
    assert!(response.execution.is_some(), "{:?}", response.diagnostics);
    let execution = response.execution.unwrap();
    assert!(
        execution.report.execution_completed,
        "{:?}",
        execution.report.halt_diagnostic
    );
    let mut req = execution.request;
    // Replay the captured commands over the requested period, including autonomous ticks.
    req.stop = GameStopPolicy::Time;
    req.relative_duration_us = duration * 1_000_000;
    // Independent energy ledger oracle uses an explicit 120-unit cap.
    req.actors[0].energy_capacity = 120;
    let stats = &mut req.actors[0].static_stats;
    stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    stats.base_atk = 1000;
    stats.crit_damage_bonus = Ratio::zero();
    stats.crit_rate = Ratio::zero();
    stats.damage_bonus = Ratio::zero();
    stats.elemental_bonus = Ratio::zero();
    req
}

use crate::simulation::tests::support::run_json as run;

#[test]
fn selected_a6_changes_only_the_actual_enhanced_soulcross_final_contact() {
    let run = |nodes: &str| {
        let source = format!(
            "options stop=victory crit=fixed;zankou char lvl=80/80 awakening={nodes} talent=1,1,1 qte=1;target hp=100000000 def=0 resist%=0;target hp=100000000 def=0 resist%=0;active zankou;repeat 4 {{zankou attack; wait(0);}} zankou skill; wait(0); repeat 4 {{zankou attack; wait(0);}} zankou skill;"
        );
        let result = crate::simulation::PreparedSourceScenario::new(
            &source,
            Default::default(),
            &Default::default(),
        )
        .unwrap()
        .run(42)
        .unwrap();
        assert!(
            result.report.execution_completed,
            "{:?}",
            result.report.halt_diagnostic
        );
        super::assert_native_replay(&result);
        result
    };
    let a = run("[]");
    let b = run("[6]");
    assert_eq!(a.report.hit_receipts.len(), b.report.hit_receipts.len());
    let mut finals = 0;
    for (base, b) in a.report.hit_receipts.iter().zip(&b.report.hit_receipts) {
        let effect = &a.report.hit_metadata(base).unwrap().packet.damage_effect_id;
        let factor = if effect == "GE_Player_Zankou_Skill3_2_Damage" {
            finals += 1;
            ExactFraction::new(49, 25).unwrap()
        } else {
            ExactFraction::new(1, 1).unwrap()
        };
        // Ten Heartwrench stacks add1.20 to the existing.25 Hunt zone.
        assert_eq!(
            b.non_crit_damage,
            base.non_crit_damage.mul(factor).unwrap(),
            "{} at{}",
            effect,
            base.time_us
        );
    }
    assert_eq!(finals, 2);
}

#[test]
fn selected_a6_counts_live_scorch_stacks_per_target() {
    let run = |nodes: &str| {
        let source = format!(
            "options stop=victory crit=fixed;
            zankou char lvl=80/80 awakening={nodes} talent=1,1,1 qte=1;
            lacrimosa char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
            target hp=100000000 def=0 resist%=0; target hp=100000000 def=0 resist%=0;
            active zankou; lacrimosa swap; wait(1.5);
            zankou attack:4; zankou skill; wait(4); zankou skill;"
        );
        let result = crate::simulation::PreparedSourceScenario::new(
            &source,
            Default::default(),
            &Default::default(),
        )
        .unwrap()
        .run(42)
        .unwrap();
        assert!(
            result.report.execution_completed,
            "{:?}",
            result.report.halt_diagnostic
        );
        super::assert_native_replay(&result);
        result
    };
    let baseline = run("[]");
    let enhanced = run("[6]");
    for (target, factor) in [(0, 221), (1, 185)] {
        let final_damage = |report: &crate::simulation::GameScenarioReport| {
            report
                .hit_receipts
                .iter()
                .find(|hit| {
                    hit.target_index == target
                        && report.hit_metadata(hit).unwrap().packet.damage_effect_id
                            == "GE_Player_Zankou_Skill3_2_Damage"
                })
                .unwrap()
                .non_crit_damage
        };
        // Hunt adds .25, Heartwrench adds 5*.12, and t0 alone has 3 Scorch stacks.
        assert_eq!(
            final_damage(&enhanced.report),
            final_damage(&baseline.report)
                .mul(ExactFraction::new(factor, 125).unwrap())
                .unwrap()
        );
    }
}

fn packets<'a>(report: &'a Value, effect: &str) -> Vec<&'a Value> {
    all_packets(report, effect)
        .into_iter()
        .filter(|hit| hit["target_index"] == 0)
        .collect()
}

fn all_packets<'a>(report: &'a Value, effect: &str) -> Vec<&'a Value> {
    report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| crate::simulation::tests::support::hit_metadata(report, hit)["packet"]["damage_effect_id"] == effect)
        .collect()
}

#[test]
fn ordinary_skill_uses_current_reality_packets_without_invented_heartwrench() {
    for (normal, skill, lead, finish) in [(8, 1, 225, 600), (1, 8, 386, 1028)] {
        let report = run(&request(normal, skill, 35, "zankou skill;"));
        assert_eq!(
            report["execution_completed"], true,
            "{} {}",
            report["halt_diagnostic"], report["rejected_action"]
        );
        let hits = packets(&report, "GE_Player_Zankou_Skill2_Damage");
        assert_eq!(hits.len(), 4);
        for (hit, time) in hits.iter().zip([122_519, 226_651, 345_053, 453_684]) {
            assert_eq!(hit["time_us"], time);
            assert_eq!(hit["non_crit_damage"], format!("{lead}/1"));
        }
        assert_eq!(
            packets(&report, "GE_Player_Zankou_Skill2_1_Damage")[0]["time_us"],
            666_135
        );
        assert_eq!(
            packets(&report, "GE_Player_Zankou_Skill2_1_Damage")[0]["non_crit_damage"],
            format!("{finish}/1")
        );
        assert!(packets(&report, "GE_Player_Zankou_DotDamage").is_empty());
        // Four*.57+1.52=3.8 energy, independent of talent and recipient count.
        assert_eq!(report["final_actor_states"][0]["granted_energy"], 3);
        assert_eq!(report["final_actor_states"][0]["charge_remainder"], "4/5");
        assert_eq!(
            all_packets(&report, "GE_Player_Zankou_Skill2_Damage").len(),
            8
        );
    }
}

fn transitions(report: &Value) -> Vec<u64> {
    report["trace"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["event_kind"] == "zankou_form_transition")
        .map(|e| e["time_us"].as_u64().unwrap())
        .collect()
}

#[test]
fn current_forms_complete_enhanced_return_and_discard_illusion_on_swap() {
    let full = run(&request(1, 1, 20, "zankou skill; wait(4); zankou skill;"));
    assert_eq!(
        full["execution_completed"], true,
        "{} {}",
        full["halt_diagnostic"], full["rejected_action"]
    );
    assert_eq!(transitions(&full), [496_507, 7_065_304]);
    assert_eq!(
        packets(&full, "GE_Player_Zankou_Skill3_2_Damage")[0]["time_us"],
        6_885_950
    );
    assert!(packets(&full, "GE_Player_Zankou_Skill4_2_Damage").is_empty());
    let swap = run(&request(
        1,
        1,
        20,
        "zankou skill; wait(0); mint swap; wait(5); zankou swap; zankou skill;",
    ));
    assert_eq!(swap["execution_completed"], true);
    assert_eq!(packets(&swap, "GE_Player_Zankou_Skill2_Damage").len(), 8);
    assert!(packets(&swap, "GE_Player_Zankou_Skill3_Damage").is_empty());
    assert!(packets(&swap, "GE_Player_Zankou_Skill4_Damage").is_empty());
}

#[test]
fn form_half_open_deadline_and_admitted_return_survive_natural_expiry() {
    for (at, entry) in [(8_496_506, false), (8_496_507, true)] {
        let mut req = request(1, 1, 20, "zankou skill; wait(8); zankou skill;");
        let last = req
            .actions
            .iter_mut()
            .rev()
            .find(|a| matches!(a, GameActionCommand::InvokeAbility { .. }))
            .unwrap();
        if let GameActionCommand::InvokeAbility { timestamp_us, .. } = last {
            *timestamp_us = at;
        }
        // Remove the authored wait; native fixtures retain explicit event times.
        req.actions
            .retain(|a| !matches!(a, GameActionCommand::Wait { .. }));
        req.input_time_contexts.clear();
        let report = run(&req);
        assert_eq!(
            report["execution_completed"], true,
            "{} {}",
            report["halt_diagnostic"], report["rejected_action"]
        );
        assert_eq!(
            packets(&report, "GE_Player_Zankou_Skill2_Damage").len(),
            if entry { 8 } else { 4 }
        );
        assert_eq!(
            packets(&report, "GE_Player_Zankou_Skill3_2_Damage").len(),
            usize::from(!entry)
        );
        if !entry {
            assert_eq!(transitions(&report), [496_507, at + 2_039_354]);
        }
    }
}

#[test]
fn interrupted_entry_cancels_unborn_transition_and_keeps_committed_cooldown() {
    let mut req = request(1, 1, 20, "zankou skill;");
    req.interrupt_events
        .push(crate::simulation::GameActorInterruptEvent {
            timestamp_us: 496_506,
            actor_index: 0,
            armor_damage: None,
        });
    let report = run(&req);
    assert!(transitions(&report).is_empty());
    assert_eq!(packets(&report, "GE_Player_Zankou_Skill2_Damage").len(), 4);
    assert!(packets(&report, "GE_Player_Zankou_Skill2_1_Damage").is_empty());
    assert_eq!(
        report["interrupt_receipts"][0]["skill_cooldown_before_us"],
        5_000_000
    );
    assert_eq!(
        report["interrupt_receipts"][0]["skill_cooldown_after_us"],
        5_000_000
    );
    req.interrupt_events[0].timestamp_us = 496_507;
    assert_eq!(transitions(&run(&req)), [496_507]);
}

#[test]
fn enhanced_entry_permission_belongs_to_the_current_reality_section() {
    for (gap, enhanced) in [("", true), ("wait(0.000001);", false)] {
        let report = run(&request(
            1,
            1,
            25,
            &format!(
                "zankou attack; zankou attack; zankou attack; zankou attack; {gap} zankou skill;"
            ),
        ));
        assert_eq!(
            report["execution_completed"], true,
            "{} {}",
            report["halt_diagnostic"], report["rejected_action"]
        );
        assert_eq!(
            packets(&report, "GE_Player_Zankou_Skill1_Damage").len(),
            if enhanced { 4 } else { 0 }
        );
        assert_eq!(
            packets(&report, "GE_Player_Zankou_Skill2_Damage").len(),
            if enhanced { 0 } else { 4 }
        );
    }
}

#[test]
fn clock_cancellation_preserves_launched_dots_and_exact_contact_boundary() {
    let mut req = request(1, 1, 40, "repeat 4 {zankou attack; wait(0);} zankou skill;");
    req.interrupt_events
        .push(crate::simulation::GameActorInterruptEvent {
            timestamp_us: 6_000_000,
            actor_index: 0,
            armor_damage: None,
        });
    let report = run(&req);
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    let ticks = packets(&report, "GE_Player_Zankou_DotDamage");
    assert_eq!(ticks.len(), 29);
    assert_eq!(ticks[0]["time_us"], 6_999_438);
    assert_eq!(ticks[0]["non_crit_damage"], "375/4");
    assert!(packets(&report, "GE_Player_Zankou_Skill1_1_Damage").is_empty());
    for (at, contacts) in [(342_266, 1), (342_267, 2)] {
        let mut req = request(1, 1, 5, "zankou attack;");
        req.interrupt_events
            .push(crate::simulation::GameActorInterruptEvent {
                timestamp_us: at,
                actor_index: 0,
                armor_damage: None,
            });
        let report = run(&req);
        assert_eq!(
            report["hit_receipts"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|h| h["target_index"] == 0)
                .count(),
            contacts
        );
    }
}

#[test]
fn reality_skill_direct_swap_uses_the_projected_jump_opening() {
    let base = request(1, 1, 15, "zankou skill; mint swap; wait(2s);");
    assert_eq!(base.actions[1].timestamp_us(), 764_301);
    for (at, accepted) in [(764_300, false), (764_301, true)] {
        let mut req = base.clone();
        req.input_time_contexts.clear();
        req.actions[1].set_timestamp_us(at);
        let report = run(&req);
        assert_eq!(report["execution_completed"], accepted, "{report}");
        assert_eq!(transitions(&report).len(), 1);
        assert_eq!(
            packets(&report, "GE_Player_Zankou_Skill2_1_Damage").len(),
            1
        );
        if !accepted {
            assert_eq!(report["rejected_action"]["reason"]["until_us"], 764_301);
        }
    }
}

#[test]
fn support_switch_gate_uses_contact_pause_and_its_exact_native_boundary() {
    let source="options stop=victory crit=fixed; mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_cycle=100;
        zankou char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        zero char lvl=80/80 awakening=0 talent=1,1,1 qte=1; target hp=100000000 def=0 resist%=0; active mint; zankou swap;";
    let base = crate::simulation::PreparedSourceScenario::new(
        source,
        Default::default(),
        &Default::default(),
    )
    .unwrap()
    .run(42)
    .unwrap()
    .request;
    for (at, accepted) in [(1_335_889, false), (1_335_890, true)] {
        let mut req = base.clone();
        req.actions.push(GameActionCommand::SwitchActor {
            timestamp_us: at,
            target_actor_index: 0,
            cooldown_us: 0,
        });
        let report = run(&req);
        assert_eq!(
            report["execution_completed"], accepted,
            "{}",
            report["halt_diagnostic"]
        );
        if !accepted {
            assert_eq!(report["rejected_action"]["reason"]["until_us"], 1_335_890);
        }
    }
    let mut interrupted = base;
    interrupted
        .interrupt_events
        .push(crate::simulation::GameActorInterruptEvent {
            timestamp_us: 500_000,
            actor_index: 1,
            armor_damage: None,
        });
    interrupted.actions.push(GameActionCommand::SwitchActor {
        timestamp_us: 500_001,
        target_actor_index: 2,
        cooldown_us: 0,
    });
    let report = run(&interrupted);
    assert_eq!(report["execution_completed"], true, "{report}");
    assert!(packets(&report, "GE_Player_Zankou_QTE_Damage").is_empty());
}

#[test]
fn skill_cooldown_is_five_real_seconds_with_exact_boundary() {
    for (at, accepted) in [(4_999_999, false), (5_000_000, true)] {
        let mut req = request(1, 1, 20, "zankou skill; wait(5); zankou skill;");
        req.actions
            .retain(|a| !matches!(a, GameActionCommand::Wait { .. }));
        req.input_time_contexts.clear();
        if let GameActionCommand::InvokeAbility { timestamp_us, .. } =
            req.actions.last_mut().unwrap()
        {
            *timestamp_us = at;
        }
        let report = run(&req);
        assert_eq!(report["execution_completed"], accepted);
        if !accepted {
            assert_eq!(
                report["rejected_action"]["reason"],
                json!({"kind":"cooldown","until_us":5_000_000})
            );
        }
    }
}
