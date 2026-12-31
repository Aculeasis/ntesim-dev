use super::*;

/// Isolate ATK-based packet arithmetic without changing HP, resources, crit
/// damage, or action timing. Tests needing other zones keep those explicit.
pub(crate) fn isolate_atk_damage(stats: &mut GameActorStaticStats) {
    stats.base_atk = 1000;
    stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    stats.crit_rate = Ratio::zero();
    stats.damage_bonus = Ratio::zero();
    stats.elemental_bonus = Ratio::zero();
    stats.elemental_bonuses.clear();
}

/// Override numeric fixtures before live admission, keeping inspection and
/// actor statistics in sync. Retain the source/native wire roundtrip check.
pub(crate) fn run_source_with(
    source: &str,
    configure: impl FnOnce(&mut crate::dsl::configuration::CompiledConfiguration),
) -> SourceScenarioReport {
    let result = prepare_source_with(source, configure).run(42).unwrap();
    assert_completed_source(&result);
    result
}

pub(crate) fn prepare_source_with(
    source: &str,
    configure: impl FnOnce(&mut crate::dsl::configuration::CompiledConfiguration),
) -> PreparedSourceScenario {
    let (script, mut config) = crate::dsl::inspection::prepare(source).unwrap();
    configure(&mut config);
    for compiled in &mut config.actors {
        compiled.projection.static_stats = compiled.actor.static_stats.clone();
    }
    PreparedSourceScenario::from_configuration(
        source,
        config,
        Default::default(),
        &ExecutionLimits::default(),
        &script,
    )
    .unwrap()
}

/// Normalize the coefficient fixtures without changing their authored action
/// or timing policy. Character-specific resources remain explicit at the call site.
pub(crate) fn action_request(character_id: &str, action: GameActionCommand) -> GameScenarioRequest {
    let mut req = sample_s1_request();
    let actor = &mut req.actors[0];
    actor.character_id = character_id.into();
    actor.weapon_id.clear();
    actor.gear_procs.clear();
    actor.set_id = None;
    actor.talent_levels = Some([1; 3]);
    actor.character_max_level = Some(80);
    actor.character_level = 80;
    actor.static_stats.base_atk = 1000;
    actor.static_stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    actor.static_stats.elemental_bonus = Ratio::zero();
    req.targets[0].resistance = Ratio::zero();
    req.targets[0].level = 80;
    req.actions = vec![action];
    req
}

pub(crate) fn sample_s1_request() -> GameScenarioRequest {
    let stats = GameActorStaticStats {
        combat_modifiers: Default::default(),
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
        gender: None,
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
        relaxed_crit: false,
        rotation_blocks: Default::default(),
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
