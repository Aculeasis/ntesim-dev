use super::*;

pub(in crate::simulation::tests) fn invoke_gear_cast(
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

pub(in crate::simulation::tests) fn invoke_gear_hook(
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

pub(in crate::simulation::tests) fn weapon_projection_tables() -> BTreeMap<String, serde_json::Value>
{
    BTreeMap::from([
        (
            "DT_ForkUpgradeStarDataTable".into(),
            ntesim_data::weapon_refinements::overlay(),
        ),
        ("CT_ForkBuff".into(), ntesim_data::weapon_curves::overlay()),
    ])
}

pub(in crate::simulation::tests) fn assert_off_field_weapon_damage(
    weapon: &str,
    proc: GearProcConfig,
    category: &str,
) {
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

pub(in crate::simulation::tests) fn gear_zone_modifiers(
    req: &crate::simulation::GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
    time_us: u64,
    target_index: usize,
) -> crate::runtime_api::HitModifiers {
    gear_zone_modifiers_for_element(req, state, time_us, target_index, None)
}

pub(in crate::simulation::tests) fn gear_zone_modifiers_for_element(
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
