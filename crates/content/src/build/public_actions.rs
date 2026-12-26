//! Existing bounded authoring policy, shared by native projection and WASM.
//! These values are research inputs, not recovered native action timing.
use super::*;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PublicAction {
    pub command: GameActionCommand,
    pub advance_us: u64,
}

pub(super) fn arc() -> PublicAction {
    PublicAction {
        command: GameActionCommand::PlayerInput {
            timestamp_us: 0,
            actor_index: 0,
            input: crate::simulation::PlayerInput::Arc,
            critical_success: false,
        },
        advance_us: 0,
    }
}

pub(super) fn critical_policy(
    character: &str,
    slot: usize,
) -> Result<crate::simulation::ResearchCritPolicy, String> {
    Ok(crate::simulation::ResearchCritPolicy {
        roll_policy: crate::simulation::ResearchCritRollPolicy::IndependentPerTargetHitV1,
        actor_sequences: BTreeMap::from([(
            character.into(),
            (slot as u64)
                .checked_add(54)
                .ok_or("critical stream identity overflow")?,
        )]),
        eligible_effects: BTreeMap::from([(character.into(), BTreeSet::from(["*".into()]))]),
    })
}

pub(super) fn project(
    character: &str,
    metadata: &Value,
) -> Result<BTreeMap<String, PublicAction>, String> {
    let mut actions = BTreeMap::new();
    for (ability, descriptor) in metadata["actions"]
        .as_object()
        .ok_or("native action metadata missing")?
    {
        let Some(kind) = descriptor["ui_primary_slot"].as_str() else {
            continue;
        };
        let Some(packet) = crate::registry::primary_packet(character, ability) else {
            continue;
        };
        if descriptor["damage_effects"].get(packet).is_none() {
            return Err(format!(
                "{character} primary packet {packet} is not owned by {ability}"
            ));
        }
        let (recovery_us, cooldown_us, energy_cost) = match kind {
            "attack" => (800_000, 0, 0),
            "skill" => (1_200_000, 6_000_000, 0),
            "burst" => (
                crate::characters::cinematics::FALLBACK_ACTION_RECOVERY_US,
                20_000_000,
                ntesim_data::character::definition(character)
                    .map(|d| d.base_energy() as u64)
                    .unwrap_or(100),
            ),
            _ => return Err(format!("unsupported native primary input role {kind}")),
        };
        let mut timing = crate::runtime_api::ActionTiming {
            recovery_us,
            cooldown_us,
            energy_cost,
            hit_delay_us: 0,
            advance_us: None,
        };
        if let Some(kit) = crate::registry::lookup_kit(character) {
            kit.project_action(kind, ability, &mut timing);
        }
        let crate::runtime_api::ActionTiming {
            recovery_us,
            cooldown_us,
            energy_cost,
            hit_delay_us,
            advance_us,
        } = timing;
        actions.insert(
            kind.into(),
            PublicAction {
                command: GameActionCommand::InvokeAbility {
                    timestamp_us: 0,
                    actor_index: 0,
                    ability_id: ability.clone(),
                    array_index: 0,
                    damage_effect_id: packet.into(),
                    atk_rate: Ratio::one(),
                    scaling_stat: Default::default(),
                    energy_cost,
                    recovery_us,
                    cooldown_us,
                    hit_delay_us,
                },
                advance_us: advance_us.unwrap_or(recovery_us),
            },
        );
    }
    if let Some(plunge) = crate::registry::lookup_kit(character).and_then(|kit| kit.public_plunge())
    {
        actions.insert("plunge".into(), plunge);
    }
    if let Some(normal) = actions.get("attack")
        && let Some(plunge) = crate::characters::source_choices::plunge(character, normal)?
    {
        actions.insert("plunge".into(), plunge);
    }
    for (kind, input, advance_us) in [
        ("special", crate::simulation::PlayerInput::Special, 800_000),
        ("dash", crate::simulation::PlayerInput::Dash, 500_000),
        ("jump", crate::simulation::PlayerInput::Jump, 0),
    ] {
        if crate::characters::player_inputs::validate(character, input).is_ok() {
            actions.insert(
                kind.into(),
                PublicAction {
                    command: GameActionCommand::PlayerInput {
                        timestamp_us: 0,
                        actor_index: 0,
                        input,
                        critical_success: false,
                    },
                    advance_us,
                },
            );
        }
    }
    actions.insert(
        "swap".into(),
        PublicAction {
            command: GameActionCommand::SwitchActor {
                timestamp_us: 0,
                target_actor_index: 0,
                cooldown_us: GameActionCommand::default_switch_cooldown(),
            },
            advance_us: 0,
        },
    );
    Ok(actions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owner_projection_keeps_research_inputs_and_canonical_packets_together() {
        let request = serde_json::from_value(json!({
            "content_id":"ntesim-current","character_id":"character:1033",
            "level":80,"max_level":80,"refinement":1,"set_count":0
        }))
        .unwrap();
        let projection =
            studio_projection::project(ntesim_data::stat_projection::frozen_tables(), &request)
                .unwrap();
        assert_eq!(projection.energy_capacity, 120);
        let skill = &projection.public_actions["skill"];
        let GameActionCommand::InvokeAbility {
            ability_id,
            damage_effect_id,
            recovery_us,
            cooldown_us,
            energy_cost,
            hit_delay_us,
            ..
        } = &skill.command
        else {
            panic!("expected ability")
        };
        assert_eq!(ability_id, "GA_Adler_Skill");
        assert_eq!(damage_effect_id, "GE_Player_Adler_Skill2_Damage");
        assert_eq!(
            (*recovery_us, *cooldown_us, *energy_cost, *hit_delay_us),
            (851_610, 0, 0, 683_512)
        );
        assert_eq!(skill.advance_us, 851_610);
        assert!(projection.public_actions.contains_key("special"));
        let mut mint = request;
        mint.character_id = "character:1019".into();
        mint.slot = 2;
        let projection =
            studio_projection::project(ntesim_data::stat_projection::frozen_tables(), &mint)
                .unwrap();
        assert!(!projection.public_actions.contains_key("special"));
        assert!(projection.public_actions.contains_key("dash"));
        assert_eq!(
            projection.stochastic_crit.actor_sequences["character:1019"],
            56
        );
        assert_eq!(
            projection.stochastic_crit.eligible_effects["character:1019"],
            BTreeSet::from(["*".into()])
        );
        mint.set_id = Some("set:Suit1".into());
        mint.set_count = 4;
        let partial =
            studio_projection::project(ntesim_data::stat_projection::frozen_tables(), &mint)
                .unwrap();
        assert!(partial.static_stats.hp > 0);
        assert!(matches!(
            &partial.equipment_projection,
            super::super::studio_equipment::EquipmentProjection::Supported { gear_procs, .. }
                if gear_procs
                    .iter()
                    .any(|proc| matches!(proc, GearProcConfig::DiabolosChaosIgnore { .. }))
        ));
    }

    #[test]
    fn burst_energy_cost_matches_character_capacity() {
        for (id, expected_energy) in [
            ("character:1003", 120), // Sakiri
            ("character:1004", 120), // Lacrimosa
            ("character:1020", 120), // Haniel
            ("character:1023", 120), // Baicang
            ("character:1033", 120), // Adler
            ("character:1036", 120), // Zankou
            ("character:1039", 120), // Fadia
            ("character:1054", 120), // Daffodil
            ("character:1070", 120), // Aurelia
            ("character:1008", 100), // Skia
            ("character:1010", 100), // Nanally
            ("character:1019", 100), // Mint
            ("character:1021", 100), // Edgar
            ("character:1025", 100), // Hathor
            ("character:1042", 100), // Blackbird
            ("character:1046", 100), // Zero
            ("character:1052", 120), // Hotori (Timepiece)
            ("character:1055", 100), // Jiuyuan
            ("character:1057", 100), // Akane Rin
            ("character:1071", 100), // Chaos
            ("character:1072", 100), // Linko
            ("character:1073", 100), // Chiz
            ("character:1075", 100), // Iroi
            ("character:1076", 60),  // Shinku (Defiant Spirit capacity 60)
            ("character:1078", 100), // Nitsa
            ("character:1090", 100), // Elyms
            ("character:1074", 120), // Exe
        ] {
            let request = serde_json::from_value(json!({
                "content_id":"ntesim-current","character_id":id,
                "level":80,"max_level":80,"refinement":1,"set_count":0
            }))
            .unwrap();
            let projection =
                studio_projection::project(ntesim_data::stat_projection::frozen_tables(), &request)
                    .unwrap();
            assert_eq!(
                projection.energy_capacity, expected_energy,
                "capacity for {id}"
            );
            if let Some(burst) = projection.public_actions.get("burst") {
                let GameActionCommand::InvokeAbility {
                    energy_cost,
                    cooldown_us,
                    ..
                } = &burst.command
                else {
                    panic!("expected ability command for burst");
                };
                assert_eq!(*energy_cost, expected_energy, "burst cost for {id}");
                if id == "character:1046" {
                    assert_eq!(*cooldown_us, 15_000_000);
                    let GameActionCommand::InvokeAbility { cooldown_us, .. } =
                        &projection.public_actions["skill"].command
                    else {
                        panic!("expected ability command for Zero Skill");
                    };
                    assert_eq!(*cooldown_us, 16_000_000);
                }
            }
        }
    }
}
