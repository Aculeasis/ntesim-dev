use super::*;

fn request(character: &str) -> GameScenarioRequest {
    let mut request = sample_s1_request();
    let actor = &mut request.actors[0];
    actor.character_id = character.into();
    actor.weapon_id.clear();
    actor.gear_procs.clear();
    actor.set_id = None;
    actor.awakening = ntesim_data::AwakeningSelection::prefix(0);
    actor.talent_levels = Some([1; 3]);
    actor.character_max_level = Some(80);
    actor.character_level = 80;
    actor.static_stats.base_atk = 1000;
    actor.static_stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    actor.static_stats.elemental_bonus = Ratio::zero();
    actor.static_stats.crit_rate = Ratio::zero();
    request.targets[0].defense = 0;
    request.targets[0].resistance = Ratio::zero();
    request.relative_duration_us = 30_000_000;
    request.actions.clear();
    request
}

fn input(time: u64, input: PlayerInput) -> GameActionCommand {
    GameActionCommand::PlayerInput {
        timestamp_us: time,
        actor_index: 0,
        input,
        critical_success: false,
    }
}

fn ability(time: u64, name: &str, packet: &str) -> GameActionCommand {
    GameActionCommand::InvokeAbility {
        timestamp_us: time,
        actor_index: 0,
        ability_id: name.into(),
        array_index: 0,
        damage_effect_id: packet.into(),
        atk_rate: Ratio::one(),
        scaling_stat: crate::simulation::NativeScalingStat::Atk,
        energy_cost: 0,
        recovery_us: 0,
        cooldown_us: 0,
        hit_delay_us: 0,
    }
}

#[test]
fn player_inputs_lacrimosa_both_forms_switch_damage_and_truck() {
    let mut req = request("character:1004");
    req.actions.push(input(0, PlayerInput::Special));
    for index in 1..=5 {
        req.actions.push(ability(
            index * 800_000,
            "GA_Lacrimosa_Melee",
            "GE_Player_Lacrimosa_Melee1_Damage",
        ));
    }
    req.actions.push(ability(
        4_800_000,
        "GA_Lacrimosa_UltraSkill",
        "GE_Player_Lacrimosa_UltraSkill1_Damage",
    ));
    req.actions.push(input(5_600_000, PlayerInput::Special));
    for index in 0..5 {
        req.actions.push(ability(
            6_400_000 + index * 800_000,
            "GA_Lacrimosa_Melee",
            "GE_Player_Lacrimosa_Melee1_Damage",
        ));
    }
    let report = run_game_scenario_report(&req, &ExecutionLimits::default()).unwrap();
    assert!(report.execution_completed);
    let direct = report
        .hit_receipts
        .iter()
        .filter(|hit| {
            report.hit_metadata(hit).unwrap().packet.damage_effect_id
                != "GE_Player_Lacrimosa_Blood_Damage"
        })
        .collect::<Vec<_>>();
    assert_eq!(direct.len(), 38);
    assert_eq!(
        direct
            .iter()
            .fold(ExactFraction::new(0, 1).unwrap(), |total, hit| {
                total.add(hit.damage).unwrap()
            }),
        ExactFraction::new(22_297, 1).unwrap()
    );
    assert_eq!(report.final_actor_states[0].attack_mode, "ranged");
    assert_eq!(
        report
            .hit_metadata(direct[0])
            .unwrap()
            .packet
            .damage_effect_id,
        "GE_Player_Lacrimosa_SwitchModB_Damage"
    );
    assert_eq!(
        report
            .hit_metadata(direct[1])
            .unwrap()
            .packet
            .damage_effect_id,
        "GE_Player_Lacrimosa_B_Melee1_Damage"
    );
    assert_eq!(
        report
            .hit_metadata(direct[16])
            .unwrap()
            .packet
            .damage_effect_id,
        "GE_Player_Lacrimosa_UltraSkillModB_Damage"
    );
}

#[test]
fn lacrimosa_explicit_melee_burst_keeps_the_callers_impact() {
    let mut req = request("character:1004");
    let mut burst = ability(
        800_000,
        "GA_Lacrimosa_UltraSkill",
        "GE_Player_Lacrimosa_UltraSkillModB_Damage",
    );
    if let GameActionCommand::InvokeAbility { hit_delay_us, .. } = &mut burst {
        *hit_delay_us = 123_456;
    }
    req.actions = vec![input(0, PlayerInput::Special), burst];
    let report = run_game_scenario_report(&req, &ExecutionLimits::default()).unwrap();
    assert!(report.execution_completed);
    let hits: Vec<_> = report
        .hit_receipts
        .iter()
        .filter(|hit| {
            report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                .starts_with("GE_Player_Lacrimosa_UltraSkillModB")
        })
        .collect();
    assert_eq!(hits.len(), 10);
    assert!(hits.iter().all(|hit| hit.time_us == 923_456));
    assert_eq!(hits[0].scaling_rate, hits[1].scaling_rate);
}

#[test]
fn player_inputs_dash_resets_chain_without_resetting_lacrimosa_form() {
    let mut req = request("character:1004");
    req.actions = vec![
        input(0, PlayerInput::Special),
        ability(
            800_000,
            "GA_Lacrimosa_Melee",
            "GE_Player_Lacrimosa_Melee1_Damage",
        ),
        input(1_600_000, PlayerInput::Dash),
        ability(
            2_100_000,
            "GA_Lacrimosa_Melee",
            "GE_Player_Lacrimosa_Melee1_Damage",
        ),
    ];
    let report = run_game_scenario_report(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(report.final_actor_states[0].attack_mode, "melee");
    let report = &report;
    let direct = |command| {
        report.hit_receipts.iter().filter(move |hit| {
            hit.command_index == Some(command)
                && report.hit_metadata(hit).unwrap().packet.damage_effect_id
                    != "GE_Player_Lacrimosa_Blood_Damage"
        })
    };
    let first = direct(1);
    let after_dash = direct(3);
    let packets = |hit: &crate::simulation::GameHitReceipt| {
        (
            report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                .clone(),
            hit.non_crit_damage,
        )
    };
    assert_eq!(first.clone().count(), 2);
    assert_eq!(
        first.map(packets).collect::<Vec<_>>(),
        after_dash.map(packets).collect::<Vec<_>>()
    );
}

#[test]
fn player_inputs_aim_selects_native_shot_and_dash_exits_for_each_owner() {
    for (character, ability_id, primary, shot, coefficient) in [
        (
            "character:1033",
            "GA_Adler_Melee",
            "GE_Player_Adler_Melee1_Damage",
            "GE_Player_Adler_Aim_Damage",
            104,
        ),
        (
            "character:1010",
            "GA_Nanally_Melee",
            "GE_Player_Nanally_Melee1_Damage",
            "GE_Player_Nanally_BranchPraojectile_Damage",
            130,
        ),
        (
            "character:1055",
            "GA_Kuhara_Melee",
            "GE_Player_Kuhara_Melee1_Damage",
            "GE_Player_Kuhara_AimAttack_Damage",
            160,
        ),
    ] {
        let mut req = request(character);
        req.actions = vec![
            input(0, PlayerInput::Special),
            ability(800_000, ability_id, primary),
            input(1_600_000, PlayerInput::Dash),
            ability(2_100_000, ability_id, primary),
        ];
        let report = run_game_scenario_report(&req, &ExecutionLimits::default()).unwrap();
        assert!(report.execution_completed);
        assert_eq!(
            report
                .hit_metadata(&report.hit_receipts[0])
                .unwrap()
                .packet
                .damage_effect_id,
            shot
        );
        assert_eq!(
            report.hit_receipts[0].non_crit_damage,
            ExactFraction::new(coefficient, 1).unwrap()
        );
        assert_eq!(
            report
                .hit_metadata(&report.hit_receipts[1])
                .unwrap()
                .packet
                .damage_effect_id,
            primary
        );
        assert_eq!(report.final_actor_states[0].attack_mode, "normal");
    }
}

#[test]
fn player_inputs_failed_admission_preserves_aim_and_reports_input_index() {
    let mut req = request("character:1033");
    req.actions = vec![
        input(0, PlayerInput::Special),
        input(100_000, PlayerInput::Dash),
    ];
    let report = run_game_scenario_report(&req, &ExecutionLimits::default()).unwrap();
    assert!(!report.execution_completed);
    assert_eq!(report.final_actor_states[0].attack_mode, "aim");
    assert!(report.hit_receipts.is_empty());
    let rejected = report.rejected_action.unwrap();
    assert_eq!(rejected.command_index, 1);
    assert!(matches!(
        rejected.reason,
        GameAdmissionReason::Recovery { until_us: 800_000 }
    ));
}

#[test]
fn player_inputs_allow_non_damage_commands() {
    let mut req = request("character:1033");
    req.actions = vec![
        input(0, PlayerInput::Special),
        input(800_000, PlayerInput::Special),
    ];
    let report = run_game_scenario_report(&req, &ExecutionLimits::default()).unwrap();
    assert!(report.hit_receipts.is_empty());
    assert_eq!(report.final_actor_states[0].attack_mode, "normal");
    req.actors[0].character_id = "character:1019".into();
    assert!(
        validate_game_request(&req, &ExecutionLimits::default())
            .unwrap_err()
            .contains("Unsupported Special")
    );
}

#[test]
fn player_inputs_skill_and_burst_exit_aim_only_when_admitted() {
    for (name, packet) in [
        ("GA_Nanally_Skill", "GE_Player_Nanally_Skill1_Damage"),
        (
            "GA_Nanally_UltraSkill",
            "GE_Player_Nanally_UltraSkill1_Damage",
        ),
    ] {
        let mut req = request("character:1010");
        req.actions = vec![
            input(0, PlayerInput::Special),
            ability(800_000, name, packet),
            ability(
                5_000_000,
                "GA_Nanally_Melee",
                "GE_Player_Nanally_Melee1_Damage",
            ),
        ];
        let report = run_game_scenario_report(&req, &ExecutionLimits::default()).unwrap();
        assert!(report.execution_completed, "{:?}", report.halt_diagnostic);
        assert_eq!(report.final_actor_states[0].attack_mode, "normal");
        assert_eq!(
            report
                .hit_metadata(
                    report
                        .hit_receipts
                        .iter()
                        .find(|hit| hit.command_index == Some(2))
                        .unwrap()
                )
                .unwrap()
                .packet
                .damage_effect_id,
            "GE_Player_Nanally_Melee1_Damage"
        );
        if let GameActionCommand::InvokeAbility { energy_cost, .. } = &mut req.actions[1] {
            *energy_cost = 1000;
        }
        let report = run_game_scenario_report(&req, &ExecutionLimits::default()).unwrap();
        assert!(!report.execution_completed);
        assert_eq!(report.final_actor_states[0].attack_mode, "aim");
    }
}

#[test]
fn player_inputs_form_change_preserves_already_scheduled_packet() {
    let mut req = request("character:1004");
    let mut delayed = ability(0, "GA_Lacrimosa_Melee", "GE_Player_Lacrimosa_Melee1_Damage");
    if let GameActionCommand::InvokeAbility { hit_delay_us, .. } = &mut delayed {
        *hit_delay_us = 2_000_000;
    }
    req.actions = vec![
        delayed,
        input(800_000, PlayerInput::Special),
        ability(
            1_600_000,
            "GA_Lacrimosa_Melee",
            "GE_Player_Lacrimosa_Melee1_Damage",
        ),
    ];
    let report = run_game_scenario_report(&req, &ExecutionLimits::default()).unwrap();
    let delayed = report
        .hit_receipts
        .iter()
        .find(|hit| hit.command_index == Some(0))
        .unwrap();
    assert_eq!(
        report
            .hit_metadata(delayed)
            .unwrap()
            .packet
            .damage_effect_id,
        "GE_Player_Lacrimosa_Melee1_Damage"
    );
    assert_eq!(delayed.time_us, 2_000_000);
    let after_switch = report
        .hit_receipts
        .iter()
        .find(|hit| hit.command_index == Some(2))
        .unwrap();
    assert_eq!(
        report
            .hit_metadata(after_switch)
            .unwrap()
            .packet
            .damage_effect_id,
        "GE_Player_Lacrimosa_B_Melee1_Damage"
    );
    assert_eq!(report.final_actor_states[0].attack_mode, "melee");
}

#[test]
fn player_inputs_special_uses_normal_talent_and_resonance() {
    for (level, awakening, damage) in [(1, 0, 790), (8, 0, 1354), (8, 3, 1462)] {
        let mut req = request("character:1004");
        req.actors[0].talent_levels = Some([level, 1, 1]);
        req.actors[0].awakening = ntesim_data::AwakeningSelection::prefix(awakening);
        req.actions = vec![input(0, PlayerInput::Special)];
        let report = run_game_scenario_report(&req, &ExecutionLimits::default()).unwrap();
        assert_eq!(
            report.hit_receipts[0].non_crit_damage,
            ExactFraction::new(damage, 1).unwrap()
        );
    }
}

#[test]
fn player_input_report_receipt_defaults_missing_critical_success() {
    let report =
        run_game_scenario_report(&request("character:1004"), &ExecutionLimits::default()).unwrap();
    let mut report_json = serde_json::to_value(report).unwrap();
    report_json["player_input_receipts"] = serde_json::json!([{
        "command_index": 0,
        "actor_index": 0,
        "time_us": 0,
        "input": "dash",
        "attack_mode_before": "normal",
        "attack_mode_after": "normal"
    }]);

    let report: GameScenarioReport = serde_json::from_value(report_json).unwrap();
    let receipt = &report.player_input_receipts[0];
    assert_eq!(receipt.input, PlayerInput::Dash);
    assert!(!receipt.critical_success);
}
