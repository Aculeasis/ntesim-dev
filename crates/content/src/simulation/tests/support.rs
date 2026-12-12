use super::*;
use crate::simulation::metadata::InputActionRole;
use serde_json::Value;

pub(crate) fn json_hit_at(report: &serde_json::Value, index: usize) -> &serde_json::Value {
    hit_metadata(report, &report["hit_receipts"][index])
}

#[derive(Debug)]
pub(crate) struct JsonHit<'a> {
    receipt: &'a serde_json::Value,
    metadata: &'a serde_json::Value,
}

impl std::ops::Index<&str> for JsonHit<'_> {
    type Output = serde_json::Value;

    fn index(&self, key: &str) -> &Self::Output {
        match key {
            "ability_id" => &self.metadata["action"][key],
            "damage_effect_id" => &self.metadata["packet"][key],
            _ => &self.receipt[key],
        }
    }
}

impl std::ops::Deref for JsonHit<'_> {
    type Target = serde_json::Value;

    fn deref(&self) -> &Self::Target {
        self.receipt
    }
}

pub(crate) fn json_hits(report: &serde_json::Value) -> Vec<JsonHit<'_>> {
    report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|receipt| JsonHit {
            receipt,
            metadata: hit_metadata(report, receipt),
        })
        .collect()
}

/// Preserve independently authored fractional formula oracles after changing
/// primary statistics. The extra raw sum exists only in tests; also reconcile
/// the public integer total against the settled receipt ledger.
pub(crate) fn formula_damage_total<T: serde::Serialize>(report: &T) -> ExactFraction {
    let report = serde_json::to_value(report).unwrap();
    let mut raw = ExactFraction::new(0, 1).unwrap();
    let mut settled = 0_u128;
    for hit in report["hit_receipts"].as_array().unwrap() {
        raw = raw
            .add(serde_json::from_value(hit["damage"].clone()).unwrap())
            .unwrap();
        settled = settled
            .checked_add(u128::from(hit["rounded_damage"].as_u64().unwrap()))
            .unwrap();
    }
    assert_eq!(
        report["total_damage_exact"],
        serde_json::json!(ExactFraction::new(settled, 1).unwrap())
    );
    assert_eq!(
        report["total_damage_dealt"].as_f64().unwrap(),
        settled as f64
    );
    raw
}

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

pub(super) fn invoke_gear_cast(
    request: &GameScenarioRequest,
    state: &mut crate::simulation::state::GameSimulatorState,
    time_us: u64,
    action: &crate::simulation::metadata::ActionMetadata,
) {
    with_gear_context(request, state, time_us, action, None, false);
}

fn with_gear_context(
    request: &GameScenarioRequest,
    state: &mut crate::simulation::state::GameSimulatorState,
    time_us: u64,
    action: &crate::simulation::metadata::ActionMetadata,
    packet: Option<&crate::simulation::metadata::PacketMetadata>,
    after_hit: bool,
) {
    let mut context = crate::runtime_api::CastContext {
        origins: &mut state.origins,
        command_index: 0,
        native_array_index: None,
        config: &request.actors[0],
        request,
        actor_index: 0,
        active_actor_index: state.active_actor_index,
        target_index: 0,
        ability_id: &action.ability_id,
        action_metadata: &action.clone().into(),
        packet_metadata: packet,
        world_time_us: time_us,
        time_us,
        hit_time_us: time_us,
        buffs: &mut state.buffs,
        actor: &mut state.actors[0],
        stamina: state.combat_stamina.as_mut(),
        team_hp_snapshot: &[],
        targets: &state.targets,
        queue: &mut crate::simulation::timer_queue::EventQueue::new(),
        sequence: &mut 0,
    };
    if after_hit {
        crate::gear::on_hit(&mut context, false, 0).unwrap();
    } else {
        crate::gear::on_cast(&mut context).unwrap();
    }
}

pub(super) fn invoke_gear_hook(
    request: &GameScenarioRequest,
    state: &mut crate::simulation::state::GameSimulatorState,
    time_us: u64,
    role: crate::simulation::metadata::InputActionRole,
    packet: &crate::simulation::metadata::PacketMetadata,
    after_hit: bool,
) {
    let mut action = declared_test_action(
        "caller-test",
        crate::simulation::metadata::ActionCategory::Skill,
    );
    action.input_role = Some(role);
    with_gear_context(request, state, time_us, &action, Some(packet), after_hit);
}

pub(super) fn weapon_projection_tables() -> BTreeMap<String, serde_json::Value> {
    BTreeMap::from([
        (
            "DT_ForkUpgradeStarDataTable".into(),
            ntesim_data::weapon_refinements::overlay(),
        ),
        ("CT_ForkBuff".into(), ntesim_data::weapon_curves::overlay()),
    ])
}

pub(crate) fn sample_s1_request() -> GameScenarioRequest {
    let stats = GameActorStaticStats {
        base_atk: 1151,
        atk: Ratio {
            numerator: 46383,
            denominator: 20,
        },
        hp: 17720,
        base_hp: None,
        hp_percent: Ratio::zero(),
        hp_flat: Ratio::zero(),
        def: 727,
        base_def: Some(727),
        def_percent: Ratio::zero(),
        def_flat: Ratio::zero(),
        crit_rate: Ratio {
            numerator: 57,
            denominator: 100,
        },
        crit_damage_bonus: Ratio {
            numerator: 47,
            denominator: 50,
        },
        healing_bonus: Ratio::zero(),
        shield_bonus: Ratio::zero(),
        break_intensity: Ratio::zero(),
        cycle_intensity: Ratio::zero(),
        break_efficiency_multiplier: Ratio::one(),
        mental_damage_bonus: Ratio::zero(),
        damage_bonus: Ratio::zero(),
        elemental_bonuses: Default::default(),
        elemental_bonus: Ratio {
            numerator: 1,
            denominator: 10,
        },
    };

    let actor = GameActorConfig {
        slot: 0,
        character_id: "character:1019".into(),
        character_level: 80,
        awakening: ntesim_data::AwakeningSelection::prefix(0),
        purchased_skill_level: 8,
        purchased_qte_level: Some(8),
        talent_levels: None,
        character_max_level: None,
        initial_hp: 17720,
        initial_hp_max: 17720,
        initial_energy: 100,
        energy_capacity: 100,
        initial_cycle: 0,
        initial_resources: Default::default(),
        cycle_gain_efficiency: ntesim_core::formula::Ratio::one(),
        weapon_id: "weapon:fork_lingganzhongjiezhe".into(),
        weapon_tier: 5,
        set_id: Some("set:Suit2".into()),
        static_stats: stats,
        gear_procs: vec![
            GearProcConfig::MindRoyaleEnergy {
                energy_grant: 18,
                cooldown_us: 20_000_000,
            },
            GearProcConfig::FirefliesCritDamage {
                crit_damage_per_stack: Ratio {
                    numerator: 2,
                    denominator: 25,
                },
                max_stacks: 7,
                duration_us: 10_000_000,
            },
        ],
    };

    let target = GameTargetConfig {
        original_atk: None,
        base_defense: None,
        // This normalized packet fixture isolates coefficients and resource flows.
        // Public source-based control cases explicitly select a nonimmune dummy.
        control_immune: true,
        target_index: 0,
        is_boss: false,
        level: 80,
        hp_max: 10_000_000,
        hp_current: 10_000_000,
        defense: 1080,
        resistance: Ratio {
            numerator: 1,
            denominator: 5,
        },
        elemental_resistances: Default::default(),
        airborne_until_us: 0,
        break_profile: None,
    };

    let actions = vec![
        GameActionCommand::InvokeAbility {
            timestamp_us: 0,
            actor_index: 0,
            ability_id: "GA_Mint019_Melee".into(),
            array_index: 7,
            damage_effect_id: "GE_Player_Mint_Melee1_Damage_New".into(),
            atk_rate: Ratio {
                numerator: 89,
                denominator: 500,
            },
            scaling_stat: crate::simulation::NativeScalingStat::Atk,
            energy_cost: 0,
            recovery_us: 800_000,
            cooldown_us: 0,
            hit_delay_us: 0,
        },
        GameActionCommand::InvokeAbility {
            timestamp_us: 1_000_000,
            actor_index: 0,
            ability_id: "GA_Mint019_Skill".into(),
            array_index: 7,
            damage_effect_id: "GE_Player_Mint_Skill1_Damage_New".into(),
            atk_rate: Ratio {
                numerator: 771,
                denominator: 500,
            },
            scaling_stat: crate::simulation::NativeScalingStat::Atk,
            energy_cost: 0,
            recovery_us: 1_200_000,
            cooldown_us: 6_000_000,
            hit_delay_us: 0,
        },
        GameActionCommand::InvokeAbility {
            timestamp_us: 2_500_000,
            actor_index: 0,
            ability_id: "GA_Mint019_UltraSkill".into(),
            array_index: 7,
            damage_effect_id: "GE_Player_Mint_UtraSkill1_Damage_New".into(),
            atk_rate: Ratio {
                numerator: 2273,
                denominator: 1000,
            },
            scaling_stat: crate::simulation::NativeScalingStat::Atk,
            energy_cost: 100,
            recovery_us: 2_000_000,
            cooldown_us: 20_000_000,
            hit_delay_us: 0,
        },
    ];

    GameScenarioRequest {
        clock_contract: Default::default(),
        timer_policy: Default::default(),
        absolute_limit_us: ExecutionLimits::default().max_horizon_us,
        schema_version: 1,
        stop: Default::default(),
        action_admission_order: Default::default(),
        action_timing: Default::default(),
        source_exhausted: false,
        source_halt: None,
        input_time_contexts: Vec::new(),
        content_id: "ntesim-current".into(),
        combat_stamina: None,
        relative_duration_us: 20_000_000,
        seed: 0,
        stochastic_crit: None,
        action_metadata: BTreeMap::new(),
        plunge_inputs: BTreeMap::new(),
        approach_inputs: Default::default(),
        hold_inputs: BTreeMap::new(),
        branch_inputs: BTreeMap::new(),
        linko_sync_inputs: BTreeMap::new(),
        dash_directions: BTreeMap::new(),
        aim_targets: BTreeMap::new(),
        actors: vec![actor],
        active_actor_index: 0,
        targets: vec![target],
        incoming_damage_events: Vec::new(),
        source_replay_binding: None,
        hp_cost_events: Vec::new(),
        interrupt_events: Vec::new(),
        tenacity_events: Vec::new(),
        parry_events: Vec::new(),
        combat_transition_events: Vec::new(),
        dummy_combat_events: Vec::new(),
        incoming_dummy_sources: Default::default(),
        incoming_damage_basis: Default::default(),
        actions,
    }
}

pub(crate) fn research_request() -> GameScenarioRequest {
    let mut req = sample_s1_request();
    req.seed = 42;
    req.actors[0].gear_procs.clear();
    req.actors[0].static_stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    req.actors[0].static_stats.elemental_bonus = Ratio::zero();
    req.actors[0].static_stats.crit_rate = Ratio {
        numerator: 1,
        denominator: 2,
    };
    req.actors[0].static_stats.crit_damage_bonus = Ratio {
        numerator: 1,
        denominator: 1,
    };
    req.action_metadata.clear();
    req.actions = (0..6)
        .map(|i| GameActionCommand::InvokeAbility {
            timestamp_us: i * 10,
            actor_index: 0,
            ability_id: "caller-test".into(),
            array_index: 0,
            damage_effect_id: "caller-effect".into(),
            atk_rate: Ratio {
                numerator: 1,
                denominator: 1,
            },
            scaling_stat: crate::simulation::NativeScalingStat::Atk,
            energy_cost: 0,
            recovery_us: 0,
            cooldown_us: 0,
            hit_delay_us: 0,
        })
        .collect();
    req.action_metadata = (0..6)
        .map(|index| {
            (
                index,
                crate::simulation::ResearchActionMetadata {
                    ability_id: "caller-test".into(),
                    damage_effect_id: "caller-effect".into(),
                    action_gameplay_tags: Some(vec!["Ability.Skill".into()]),
                    input_action_role: None,
                    damage_type_ex: Some("EExecutionDamageTypeEX::DAMAGE_TYPE_NATURE".into()),
                    damage_source_category: None,
                    fixed_crit_rate: Some(crate::simulation::ResearchFixedCritRate::NoOverride),
                    unbal_value: None,
                    packet_ga_name_binding: None,
                },
            )
        })
        .collect();
    req.stochastic_crit = Some(ResearchCritPolicy {
        roll_policy: ResearchCritRollPolicy::IndependentPerTargetHitV1,
        eligible_effects: BTreeMap::from([(
            "character:1019".into(),
            BTreeSet::from(["caller-effect".into()]),
        )]),
        actor_sequences: BTreeMap::from([("character:1019".into(), 54)]),
    });
    req
}

pub(super) fn assert_off_field_weapon_damage(weapon: &str, proc: GearProcConfig, category: &str) {
    let mut req = research_request();
    req.stochastic_crit = None;
    req.targets[0].resistance = Ratio::zero();
    req.actors[0].weapon_id = weapon.into();
    req.actors[0].gear_procs = vec![proc];
    req.actors[0].static_stats.crit_rate = Ratio::zero();
    req.actors[0].static_stats.damage_bonus = Ratio {
        numerator: 1,
        denominator: 10,
    };
    let mut ally = req.actors[0].clone();
    ally.slot = 1;
    ally.weapon_id.clear();
    ally.gear_procs.clear();
    req.actors.push(ally);

    let mut wearer = req.actions[0].clone();
    if let GameActionCommand::InvokeAbility { hit_delay_us, .. } = &mut wearer {
        *hit_delay_us = 2_000_000;
    }
    let mut peer = req.actions[0].clone();
    if let GameActionCommand::InvokeAbility {
        timestamp_us,
        actor_index,
        ..
    } = &mut peer
    {
        *timestamp_us = 1_500_000;
        *actor_index = 1;
    }
    req.actions = vec![wearer, super::support::switch(1_000_000, 1), peer];
    let mut packet = req.action_metadata[&0].clone();
    packet.damage_source_category = Some(format!(
        "EExecutionDamageSourceCategory::DAMAGE_SOURCE_CATEGORY_{category}"
    ));
    req.action_metadata = [(0, packet.clone()), (2, packet)].into();

    let report = super::support::run_completed(&req);
    let hits = report["hit_receipts"].as_array().unwrap();
    assert_eq!(hits.len(), 2);
    for (hit, (owner, time, damage)) in hits
        .iter()
        .zip([(1, 1_500_000, "550/1"), (0, 2_000_000, "650/1")])
    {
        assert_eq!(hit["actor_index"], owner);
        assert_eq!(hit["active_actor_index"], 1);
        assert_eq!(hit["time_us"], time);
        assert_eq!(hit["non_crit_damage"], damage);
    }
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

/// Shared fixture for weapon passives triggered by Redirect Skill casts:
/// one synthetic action slot, cleared actions, caller-test metadata.
pub(crate) fn redirect_weapon_fixture(
    weapon_id: &str,
    procs: Vec<GearProcConfig>,
    atk: Ratio,
) -> GameScenarioRequest {
    let mut req = research_request();
    req.stochastic_crit = None;
    req.relative_duration_us = 40_000_000;
    req.actors[0].weapon_id = weapon_id.into();
    req.actors[0].gear_procs = procs;
    req.actors[0].static_stats.base_atk = 1000;
    req.actors[0].static_stats.atk = atk;
    req.actors[0].static_stats.crit_rate = Ratio::zero();
    req.targets[0].resistance = Ratio::zero();
    let metadata = req.action_metadata[&0].clone();
    req.actions.clear();
    req.action_metadata.clear();
    req.action_metadata.insert(0, metadata);
    req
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

pub(super) fn gear_zone_modifiers(
    req: &crate::simulation::GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
    time_us: u64,
    target_index: usize,
) -> crate::runtime_api::HitModifiers {
    gear_zone_modifiers_for_element(req, state, time_us, target_index, None)
}

pub(super) fn gear_zone_modifiers_for_element(
    req: &crate::simulation::GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
    time_us: u64,
    target_index: usize,
    element: Option<crate::simulation::metadata::DamageElement>,
) -> crate::runtime_api::HitModifiers {
    let action_metadata = super::support::declared_test_action(
        "GA_Test",
        crate::simulation::metadata::ActionCategory::Melee,
    );
    let owned_status_counts = BTreeMap::new();
    let buff_stats = BTreeMap::new();
    let ctx = crate::runtime_api::DamageContext {
        foreign_dot_stacks: 0,
        packet_group_id: None,
        command_index: 0,
        config: &req.actors[0],
        ability_id: "GA_Test",
        action_metadata: &action_metadata,
        target: &state.targets[target_index],
        actor: &state.actors[0],
        world_time_us: time_us,
        time_us,
        damage_effect_id: "GE_Test_Damage",
        actor_index: 0,
        active_actor_index: 0,
        target_count: 1,
        target_index,
        buffs: &state.buffs,
        buff_stats: (&buff_stats).into(),
        owned_status_counts: &owned_status_counts,
        team_has_three_elements: false,
    };
    let packet = crate::simulation::metadata::PacketMetadata {
        damage_effect_id: "GE_Test_Damage".into(),
        native_ga_name: None,
        native_damage_type_ex: format!(
            "EExecutionDamageTypeEX::DAMAGE_TYPE_{}",
            element.as_ref().map_or("NATURE", |element| element
                .actor_element_name()
                .unwrap_or("PHYSICAL"))
        ),
        native_damage_source_category: None,
        damage_kind: ntesim_core::combat::DamageKind::Elemental,
        element,
        fixed_crit_rate: None,
        unbal_value: None,
        fixed_crit_rate_provenance: None,
        unbal_value_provenance: None,
        semantic_tags: BTreeSet::new(),
        semantic_provenance: None,
        source_evidence: None,
        provenance: crate::simulation::metadata::MetadataProvenance::Modeled,
        packet_kind: Default::default(),
    };
    crate::gear::damage_bonus(
        &ctx,
        &packet,
        crate::runtime_api::HitModifiers::new(ExactFraction::new(0, 1).unwrap()).unwrap(),
    )
    .unwrap()
}

pub(crate) fn hit_metadata<'a>(
    report: &'a serde_json::Value,
    hit: &serde_json::Value,
) -> &'a serde_json::Value {
    let id = hit["metadata_id"]
        .as_u64()
        .expect("hit_receipt metadata_id") as usize;
    &report["metadata_catalog"][id]
}

pub(crate) fn action_metadata<'a>(
    report: &'a serde_json::Value,
    entry: &'a serde_json::Value,
) -> &'a serde_json::Value {
    let id = entry["metadata_id"]
        .as_u64()
        .expect("action_metadata_ledger metadata_id") as usize;
    &report["metadata_catalog"][id]
}

#[allow(dead_code)]
pub(crate) fn entry_has_command(entry: &serde_json::Value, command_index: usize) -> bool {
    entry["command_indices"]
        .as_array()
        .is_some_and(|items| items.iter().any(|item| item == command_index))
}

#[allow(dead_code)]
pub(crate) fn final_buffs(report: &serde_json::Value) -> Vec<serde_json::Value> {
    let catalog = report["buff_catalog"].as_array();
    report["final_buff_state"]["instances"]
        .as_array()
        .expect("report final_buff_state.instances")
        .iter()
        .map(|entry| {
            let def_id = entry["buff_def_id"].as_u64().expect("buff_def_id") as usize;
            let mut merged = catalog
                .and_then(|entries| entries.get(def_id))
                .and_then(|value| value.as_object())
                .expect("buff_catalog entry")
                .clone();
            if let Some(obj) = entry.as_object() {
                for (key, value) in obj {
                    merged.insert(key.clone(), value.clone());
                }
            }
            serde_json::Value::Object(merged)
        })
        .collect()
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

/// Independent interval union for World-time gear-window arithmetic. Receipts
/// stay on A; this deliberately does not call the production clock converter.
pub(super) fn world_time_at(report: &serde_json::Value, time_us: u64) -> u64 {
    let mut spans: Vec<_> = report["timer_pauses"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| {
            (
                p["start_absolute_us"].as_u64().unwrap().min(time_us),
                p["end_absolute_us"].as_u64().unwrap().min(time_us),
            )
        })
        .collect();
    spans.sort_unstable();
    let (mut end, mut paused) = (0, 0);
    for (start, stop) in spans {
        paused += stop.saturating_sub(start.max(end));
        end = end.max(stop);
    }
    time_us - paused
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
