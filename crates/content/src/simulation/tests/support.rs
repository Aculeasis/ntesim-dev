mod equipment;
mod receipts;
mod requests;
pub(crate) use equipment::redirect_weapon_fixture;
pub(super) use equipment::{
    assert_off_field_weapon_damage, gear_zone_modifiers, gear_zone_modifiers_for_element,
    invoke_gear_cast, invoke_gear_hook, weapon_projection_tables,
};
pub(crate) use receipts::*;
pub(crate) use requests::*;

use super::*;
use crate::simulation::metadata::InputActionRole;
use serde_json::Value;

/// Keep authored fixtures on the live native clock before applying independent
/// numeric stat overrides. Positive contact remains the same in these fixtures.
pub(crate) fn live_source_request(source: &str) -> GameScenarioRequest {
    let result = crate::simulation::PreparedSourceScenario::new(
        source,
        Default::default(),
        &ExecutionLimits::default(),
    )
    .unwrap()
    .run(42)
    .unwrap();
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    result.request
}

pub(crate) fn declared_test_action(
    ability_id: &str,
    category: crate::simulation::metadata::ActionCategory,
) -> crate::simulation::metadata::ActionMetadata {
    crate::simulation::metadata::ActionMetadata {
        categories: std::collections::BTreeSet::from([category]),
        gameplay_tags: vec![category.native_tag().to_owned()],
        ability_id: ability_id.to_owned(),
        native_ability_index: None,
        input_role: None,
        input_role_provenance: None,
        primary_slot: None,
        source_evidence: None,
        identity_evidence: None,
        provenance: crate::simulation::metadata::MetadataProvenance::Modeled,
    }
}

/// Append one synthetic single-packet ability with an explicit input role.
pub(crate) fn append_synthetic_cast(
    req: &mut GameScenarioRequest,
    time_us: u64,
    role: crate::simulation::metadata::InputActionRole,
    hit_delay_us: u64,
    damage_source_category: Option<&str>,
) {
    let index = req.actions.len();
    req.actions.push(GameActionCommand::InvokeAbility {
        timestamp_us: time_us,
        actor_index: 0,
        ability_id: "caller-test".into(),
        damage_effect_id: "caller-effect".into(),
        array_index: 0,
        atk_rate: Ratio::one(),
        scaling_stat: crate::simulation::NativeScalingStat::Atk,
        energy_cost: 0,
        recovery_us: 0,
        cooldown_us: 0,
        hit_delay_us,
    });
    let mut metadata = req.action_metadata[&0].clone();
    metadata.input_action_role = Some(role);
    metadata.action_gameplay_tags = Some(vec!["Ability.Melee".into()]);
    if let Some(category) = damage_source_category {
        metadata.damage_source_category = Some(category.into());
    }
    req.action_metadata.insert(index, metadata);
}

impl crate::simulation::state::GameSimulatorState {
    /// Unit fixtures that bypass the scheduler must advance its clock and
    /// cached owner coordinates together. Paused execution uses PreparedExecution.
    pub(crate) fn advance_unpaused_test_clock(&mut self, now: u64) {
        assert!(!self.mode_clock.is_paused());
        let delta = now.saturating_sub(self.current_time_us);
        self.mode_clock.advance_to(now).unwrap();
        self.current_time_us = now;
        if let Some(actor) = self.actors.get_mut(self.active_actor_index) {
            actor.field_time_absolute_us += delta;
            actor.field_time_relative_us += delta;
        }
        let world = self.mode_clock.relative_us();
        for actor in &mut self.actors {
            actor.world_time_us = world;
            actor.ability_cooldowns.advance(now, world).unwrap();
        }
    }
}

pub(crate) fn make_action(
    timestamp_us: u64,
    actor_index: usize,
    ability_id: &str,
    damage_effect_id: &str,
    energy_cost: u64,
    cooldown_us: u64,
) -> GameActionCommand {
    GameActionCommand::InvokeAbility {
        timestamp_us,
        actor_index,
        ability_id: ability_id.into(),
        damage_effect_id: damage_effect_id.into(),
        array_index: 0,
        atk_rate: Ratio::one(),
        scaling_stat: crate::simulation::NativeScalingStat::Atk,
        energy_cost,
        recovery_us: 0,
        cooldown_us,
        hit_delay_us: 100,
    }
}

pub(crate) fn append_elemental_hit(
    req: &mut GameScenarioRequest,
    actor: usize,
    time: u64,
    role: InputActionRole,
    element: &str,
    delay: u64,
) {
    let index = req.actions.len();
    req.actions.push(GameActionCommand::InvokeAbility {
        timestamp_us: time,
        actor_index: actor,
        ability_id: "caller-test".into(),
        damage_effect_id: "caller-effect".into(),
        array_index: 0,
        atk_rate: Ratio::one(),
        scaling_stat: crate::simulation::NativeScalingStat::Atk,
        energy_cost: 0,
        recovery_us: 0,
        cooldown_us: 0,
        hit_delay_us: delay,
    });
    let mut metadata = req.action_metadata[&0].clone();
    metadata.input_action_role = Some(role);
    metadata.action_gameplay_tags = Some(vec!["Ability.Melee".into()]);
    metadata.damage_source_category =
        Some("EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_A".into());
    metadata.damage_type_ex = Some(format!("EExecutionDamageTypeEX::DAMAGE_TYPE_{element}"));
    req.action_metadata.insert(index, metadata);
}

pub(crate) fn run_json(req: &GameScenarioRequest) -> Value {
    run_game_scenario(req, &ExecutionLimits::default()).unwrap()
}

fn prepare_source(source: &str) -> PreparedSourceScenario {
    PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap()
}

pub(crate) fn run_source(source: &str) -> SourceScenarioReport {
    prepare_source(source).run(42).unwrap()
}

pub(crate) fn packet_charge(effect_id: &str) -> ExactFraction {
    let row = ntesim_data::native_action_metadata::resolve_damage_effect(
        "ntesim-current",
        ntesim_data::stat_projection::frozen_tables(),
        effect_id,
    )
    .unwrap();
    let raw = row
        .raw_row
        .as_ref()
        .and_then(|row| row.get("ChargeAdd"))
        .unwrap_or_else(|| panic!("{effect_id} has no ChargeAdd row"));
    let scalar = ntesim_data::native::parse_native_scalar(raw).unwrap();
    ExactFraction::new(scalar.numerator(), scalar.denominator()).unwrap()
}

pub(crate) fn run_completed(req: &GameScenarioRequest) -> Value {
    let report = run_json(req);
    assert_eq!(
        report["execution_completed"], true,
        "{} {}",
        report["halt_diagnostic"], report["rejected_action"]
    );
    report
}

pub(crate) fn jump(time: u64) -> GameActionCommand {
    GameActionCommand::PlayerInput {
        timestamp_us: time,
        actor_index: 0,
        input: PlayerInput::Jump,
        critical_success: false,
    }
}

pub(crate) fn run_exported_source(source: &str) -> SourceScenarioReport {
    let prepared = prepare_source(source);
    let prepared = PreparedSourceScenario::from_export(
        &serde_json::from_slice(&serde_json::to_vec(&prepared.export()).unwrap()).unwrap(),
        &Default::default(),
    )
    .unwrap();
    prepared.run(42).unwrap()
}

pub(crate) fn assert_completed_source(result: &SourceScenarioReport) {
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    super::assert_native_replay(result);
}

pub(crate) fn switch(time: u64, actor: usize) -> GameActionCommand {
    GameActionCommand::SwitchActor {
        timestamp_us: time,
        target_actor_index: actor,
        cooldown_us: 0,
    }
}

pub(crate) fn mint_cast(t: u64, actor: usize, ultimate: bool, delay: u64) -> GameActionCommand {
    GameActionCommand::InvokeAbility {
        timestamp_us: t,
        actor_index: actor,
        ability_id: if ultimate {
            "GA_Mint019_UltraSkill"
        } else {
            "GA_Mint019_Melee"
        }
        .into(),
        damage_effect_id: if ultimate {
            "GE_Player_Mint_UtraSkill1_Damage_New"
        } else {
            "GE_Player_Mint_Melee1_Damage_New"
        }
        .into(),
        array_index: 0,
        atk_rate: Ratio::one(),
        scaling_stat: crate::simulation::NativeScalingStat::Atk,
        energy_cost: 0,
        recovery_us: 0,
        cooldown_us: 0,
        hit_delay_us: delay,
    }
}

pub(crate) fn run_completed_source(text: &str) -> SourceScenarioReport {
    let result = run_source(text);
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    result
}

pub(crate) fn exact(value: &Value) -> ExactFraction {
    serde_json::from_value(value.clone()).unwrap()
}

pub(crate) fn run_report(req: &GameScenarioRequest) -> GameScenarioReport {
    run_game_scenario_report(req, &Default::default()).unwrap()
}

pub(crate) fn run_exported_value(source: &str) -> SourceScenarioReport {
    let prepared = prepare_source(source);
    PreparedSourceScenario::from_export(
        &serde_json::from_value(serde_json::to_value(prepared.export()).unwrap()).unwrap(),
        &Default::default(),
    )
    .unwrap()
    .run(42)
    .unwrap()
}

pub(crate) fn charge_sum(packets: &[(&str, u32)]) -> ExactFraction {
    packets
        .iter()
        .flat_map(|(effect, count)| {
            std::iter::repeat_n(packet_charge(effect), usize::try_from(*count).unwrap())
        })
        .fold(ExactFraction::new(0, 1).unwrap(), |sum, charge| {
            sum.add(charge).unwrap()
        })
}

pub(crate) fn trace_times(report: &serde_json::Value, kind: &str) -> Vec<u64> {
    report["trace"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["event_kind"] == kind)
        .map(|event| event["time_us"].as_u64().unwrap())
        .collect()
}

pub(crate) fn base_damage(table: &[(&str, u64)], effect: &str) -> u64 {
    table
        .iter()
        .find(|(candidate, _)| *candidate == effect)
        .unwrap_or_else(|| panic!("unexpected packet {effect}"))
        .1
}

pub(crate) fn run_script(source: &str) -> SourceScenarioReport {
    prepare_source(source).run(1).unwrap()
}

pub(crate) fn fraction(n: u128, d: u128) -> ExactFraction {
    ExactFraction::new(n, d).unwrap()
}

pub(crate) fn stationary_hold(duration_us: u64) -> GameHoldInput {
    GameHoldInput {
        duration_us,
        moving: false,
        reserved_stocks: None,
    }
}

pub(crate) fn current_resource(report: &Value, key: &str) -> Value {
    report["final_actor_states"][0]["fractional_resources"][key]["current"].clone()
}

/// Independent test arithmetic, separate from the engine's reduction and rounding.
pub(crate) fn reduced(n: u128, d: u128) -> (u128, u128) {
    let (mut a, mut b) = (n, d);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    (n / a, d / a)
}

pub(crate) fn buff_stacks(report: &Value, id: &str) -> u32 {
    final_buffs(report)
        .iter()
        .filter(|buff| buff["id"] == id)
        .map(|buff| buff["stacks"].as_u64().unwrap() as u32)
        .sum()
}

pub(super) fn assert_packet_categories(
    weapon: &str,
    proc: GearProcConfig,
    eligible: &str,
    other: &str,
    input_tag: &str,
) {
    let mut req = research_request();
    req.stochastic_crit = None;
    req.actors[0].weapon_id = weapon.into();
    req.actors[0].gear_procs = vec![proc];
    req.actors[0].static_stats.damage_bonus = Ratio {
        numerator: 1,
        denominator: 10,
    };
    req.actors[0].static_stats.crit_rate = Ratio::zero();
    req.targets[0].resistance = Ratio::zero();
    let cases = [
        (eligible, "NATURE"),
        (eligible, "NORMAL"),
        (eligible, "COSMOS"),
        (other, "NATURE"),
        ("Q", "NATURE"),
        ("H", "NATURE"),
        ("B", "NATURE"),
        ("F", "NATURE"),
        ("P", "NATURE"),
        ("R", "NATURE"),
        ("T", "NATURE"),
        ("X", "NATURE"),
        ("Z", "NATURE"),
    ];
    let action = req.actions[0].clone();
    let metadata = req.action_metadata[&0].clone();
    req.actions.clear();
    req.action_metadata.clear();
    for (index, (category, element)) in cases.into_iter().enumerate() {
        let mut command = action.clone();
        if let GameActionCommand::InvokeAbility { timestamp_us, .. } = &mut command {
            *timestamp_us = index as u64 * 10;
        }
        req.actions.push(command);
        let mut m = metadata.clone();
        // Deliberately mismatch the action tag and the eligible packet category.
        m.action_gameplay_tags = Some(vec![input_tag.into()]);
        m.damage_source_category = Some(format!(
            "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_{category}"
        ));
        m.damage_type_ex = Some(format!("EExecutionDamageTypeEX::DAMAGE_TYPE_{element}"));
        req.action_metadata.insert(index, m);
    }
    let report = run_completed(&req);
    // 1000 ATK * .5 DEF * (1 + .1 general + .12 eligible weapon).
    assert_eq!(
        report["hit_receipts"].as_array().unwrap().len(),
        cases.len()
    );
    for (index, hit) in report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        assert_eq!(hit["rounded_damage"], if index < 3 { 610 } else { 550 });
    }
    let mut duplicate = req.clone();
    duplicate.actors[0]
        .gear_procs
        .push(req.actors[0].gear_procs[0].clone());
    assert!(
        run_game_scenario(&duplicate, &ExecutionLimits::default())
            .unwrap_err()
            .contains("duplicates")
    );
    for category in [
        None,
        Some("EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_NULL"),
    ] {
        let mut invalid = req.clone();
        invalid
            .action_metadata
            .get_mut(&0)
            .unwrap()
            .damage_source_category = category.map(str::to_owned);
        assert!(
            run_game_scenario(&invalid, &ExecutionLimits::default())
                .unwrap_err()
                .contains("classification")
        );
    }
    req.actors[0].weapon_id.clear();
    assert!(
        run_game_scenario(&req, &ExecutionLimits::default())
            .unwrap_err()
            .contains("requires equipped")
    );
}

pub(crate) fn run_prepared_json(req: &GameScenarioRequest) -> Value {
    let limits = ExecutionLimits::default();
    let packets = crate::simulation::validation::validate_and_resolve(req, &limits).unwrap();
    let mut execution =
        crate::simulation::runtime::PreparedExecution::new(req, req.seed, &[], &[]).unwrap();
    execution
        .process_events(req, &limits, &packets, &[], &[])
        .unwrap();
    serde_json::to_value(execution.into_report(req, req.seed).unwrap()).unwrap()
}

pub(super) fn run_with_parentage(req: &GameScenarioRequest) -> GameScenarioReport {
    let report = run_report(req);
    assert!(
        report.success && report.execution_completed,
        "{:?}",
        report.halt_diagnostic
    );
    report.validate_damage_parentage().unwrap();
    report
}

pub(super) fn assert_single_basic_hit(
    report: &Value,
    expected_num: impl std::fmt::Display,
    expected_den: impl std::fmt::Display,
) {
    assert_eq!(report["hits_settled"], 1);
    assert_eq!(
        report["hit_receipts"][0]["non_crit_damage"],
        serde_json::json!(format!("{}/{}", expected_num, expected_den))
    );
    assert_eq!(
        hit_metadata(report, &report["hit_receipts"][0])["packet"]["native_damage_source_category"],
        "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_A"
    );
}
