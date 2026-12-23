use super::{compiler::*, inspection::*, validation::DiagnosticCode};

const CONFIG: &str = "options duration=20;\n\
mint char lvl=80/80 awakening=0 talent=1,2,3,6 start_energy=0 start_cycle=20;\n\
mint add stats atk%=0.1+0.2 atk=10.1 hp=150;\n\
target hp=10000000 def=0 resist%=0;\n\
active mint;\n";

#[test]
fn puka_projects_one_cumulative_row_per_member_without_changing_authored_stats() {
    let compile = |option: &str, additions: &str| {
        let response = compile_response(&SourceRequest {
            source: format!(
                "options duration=20 {option};
                 mint char lvl=80/80 awakening=0 talent=1,2,3,6;
                 mint add stats atk%=0.3 atk=10.1 hp=150;
                 adler char lvl=80/80 awakening=0 talent=1;
                 {additions}
                 target hp=10000000 def=0 resist%=0;
                 active mint; mint attack;"
            ),
            limits: Default::default(),
        });
        assert!(
            response.diagnostics.is_empty(),
            "{:?}",
            response.diagnostics
        );
        (response.party.unwrap(), response.compiled.unwrap())
    };
    let (baseline, omitted) = compile("", "");
    assert!(omitted.options.get("puka").is_none());
    for (level, stats) in [
        (0, ""),
        (1, "atk=2 cr%=0.001"),
        (11, "atk=14 def=16 hp=220 cr%=0.013 cd%=0.024 ci=6 bi=7"),
        (20, "atk=28 def=30 hp=420 cr%=0.025 cd%=0.05 ci=12 bi=12"),
    ] {
        let (party, compiled) = compile(&format!("puka={level}"), "");
        assert_eq!(compiled.options["puka"], level);
        let manual = if level == 0 {
            baseline.clone()
        } else {
            compile(
                "",
                &format!("mint add stats {stats}; adler add stats {stats};"),
            )
            .0
        };
        for (i, actor) in party.actors.iter().enumerate() {
            assert_eq!(actor.additive_stats, baseline.actors[i].additive_stats);
            assert_eq!(actor.initial_hp, manual.actors[i].initial_hp);
            assert_eq!(
                actor
                    .build_decomposition
                    .contributions
                    .iter()
                    .any(|c| c.source == crate::build::StatSource::Puka),
                level > 0
            );
            for stats in [
                &actor.static_stats,
                &compiled.request.actors[i].static_stats,
            ] {
                assert_eq!(
                    serde_json::to_value(stats).unwrap(),
                    serde_json::to_value(&manual.actors[i].static_stats).unwrap(),
                    "actor {i} at level {level}"
                );
            }
        }
    }
}

#[test]
fn contemplative_cat_fons_is_exact_and_retained_on_the_weapon() {
    let source = |equipment: &str| {
        format!(
            "options duration=5;\n\
             chiz char lvl=80/80 awakening=0 talent=1;\n\
             chiz add weapon={equipment};\n\
             target hp=100000000 def=0 resist%=0; active chiz; chiz attack;"
        )
    };
    for (field, expected) in [
        ("", None),
        (" fons=0", Some(0)),
        (" fons=10*100000", Some(1_000_000)),
        (" fons=9007199254740991", Some(crate::MAX_SAFE_INTEGER)),
    ] {
        let response = super::source::compile_response(&SourceRequest {
            source: source(&format!("fork_mamen refine=1{field}")),
            limits: Default::default(),
        });
        assert!(
            response.diagnostics.is_empty(),
            "{:?}",
            response.diagnostics
        );
        let json = serde_json::to_value(response).unwrap();
        assert_eq!(
            json["party"]["actors"][0]["weapon"]
                .get("fons")
                .and_then(|n| n.as_u64()),
            expected
        );
        let request = &json["compiled"]["request"];
        assert!(
            request["actors"][0]["gear_procs"]
                .as_array()
                .unwrap()
                .iter()
                .any(|proc| proc["kind"] == "mamen_fons"
                    && proc.get("fons").and_then(|n| n.as_u64()) == expected)
        );
        assert!(request.get("start_fons").is_none());
        assert!(json["options"].get("start_fons").is_none());
        assert!(json["party"].get("start_fons").is_none());
    }

    for equipment in [
        "fork_mamen refine=1 fons=-1",
        "fork_mamen refine=1 fons=1.00000000000000001",
        "fork_mamen refine=1 fons=9007199254740992",
        "fork_mamen refine=1 fons=0 fons=1",
        "fork_kite refine=1 fons=0",
    ] {
        let response = inspect_response(&InspectionRequest {
            source: source(equipment),
        });
        assert!(response.party.is_none(), "{equipment}");
        assert_eq!(response.diagnostics[0].loc.line, 3, "{equipment}");
        let message = response.diagnostics[0].message.to_lowercase();
        assert!(
            message.contains("fons") || message.contains("integer"),
            "{message}"
        );
    }
}

#[test]
fn inspection_compiles_street_boxer_permanent_crit_at_four_pieces_without_execution() {
    for count in 0..=4 {
        let set = if count == 0 {
            String::new()
        } else {
            format!("mint add cartridge=streetboxer count={count};")
        };
        let response = inspect_response(&InspectionRequest {
            source: format!(
                "options duration=1; mint char lvl=80/80 awakening=0 talent=1; {set} mint add stats cr%=0.30; target hp=1000000 def=0 resist%=0; active mint; while 1 {{}}"
            ),
        });
        assert!(
            response.diagnostics.is_empty(),
            "{:?}",
            response.diagnostics
        );
        let party = response.party.unwrap();
        let actor = &party.actors[0];
        actor
            .build_decomposition
            .validate_static_stats(&actor.static_stats)
            .unwrap();
        assert_eq!(
            actor.static_stats.crit_rate,
            if count == 4 {
                ntesim_core::formula::Ratio {
                    numerator: 49,
                    denominator: 100,
                }
            } else {
                ntesim_core::formula::Ratio {
                    numerator: 7,
                    denominator: 20,
                }
            }
        );
    }
}

#[test]
fn inspection_returns_exact_static_party_without_executing_or_lowering_rotation() {
    let request = InspectionRequest {
        source: format!("{CONFIG}while 1 {{}}"),
    };
    let response = inspect_response(&request);
    assert!(
        response.diagnostics.is_empty(),
        "{:?}",
        response.diagnostics
    );
    let party = response.party.unwrap();
    assert_eq!(party.schema_version, 1);
    assert_eq!(party.content_id, "ntesim-current");
    assert_eq!(party.active_actor_index, 0);
    assert_eq!(party.actors.len(), 1);
    let actor = &party.actors[0];
    assert_eq!(actor.slot, 0);
    assert_eq!(actor.character_id, "character:1019");
    assert_eq!((actor.loc.line, actor.loc.column), (2, 1));
    assert_eq!(actor.talent_levels, [1, 2, 3]);
    assert_eq!(actor.purchased_qte_level, 6);
    assert!(actor.weapon.is_none());
    assert!(actor.set.is_none());
    // Independently checked level-80 Mint: base ATK 596; 596*1.30+10.1=784.9.
    assert_eq!(actor.static_stats.base_atk, 596);
    let decomposition = &actor.build_decomposition;
    assert_eq!(
        decomposition.atk,
        crate::simulation::ExactFraction::new(7849, 10).unwrap()
    );
    assert_eq!(
        decomposition.hp,
        crate::simulation::ExactFraction::new(12270, 1).unwrap()
    );
    assert!(
        decomposition
            .contributions
            .iter()
            .any(|c| c.source == crate::build::StatSource::Authored
                && c.attribute_id == "AtkAdd"
                && c.amount == crate::simulation::ExactFraction::new(101, 10).unwrap())
    );
    assert_eq!(
        actor.static_stats.atk.numerator * 10,
        7849 * actor.static_stats.atk.denominator
    );
    assert_eq!(actor.static_stats.hp, 12_270);
    assert_eq!(actor.static_stats.def, 727);
    assert_eq!(actor.initial_hp, 12_270);
    assert_eq!(actor.initial_energy, 0);
    assert_eq!(actor.initial_cycle, 20);
    assert_eq!(actor.charge_efficiency, ntesim_core::formula::Ratio::one());
    let json = serde_json::to_value(&party).unwrap();
    assert!(json["actors"][0].get("name").is_none());
    let decoded: PartyInspection = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(decoded).unwrap(), json);
}

#[test]
fn inspected_equipped_party_matches_every_native_execution_actor_in_authored_order() {
    let source = include_str!("../../../../presets/studio/s4.nte");
    let response = compile_response(&SourceRequest {
        source: source.into(),
        limits: Default::default(),
    });
    assert!(response.diagnostics.is_empty());
    let party = response.party.unwrap();
    let compiled = response.compiled.unwrap();
    assert_eq!(party.actors.len(), 4);
    for (preview, actor) in party.actors.iter().zip(&compiled.request.actors) {
        assert_eq!(preview.slot, actor.slot);
        assert_eq!(preview.character_id, actor.character_id);
        assert_eq!(Some(preview.purchased_qte_level), actor.purchased_qte_level);
        assert_eq!(
            preview
                .weapon
                .as_ref()
                .map_or("", |weapon| weapon.id.as_str()),
            actor.weapon_id
        );
        if let Some(weapon) = &preview.weapon {
            assert_eq!(weapon.refinement, actor.weapon_tier);
            assert_eq!(weapon.level, 80);
        }
        assert_eq!(
            preview.set.as_ref().map(|set| &set.id),
            actor.set_id.as_ref()
        );
        assert_eq!(
            serde_json::to_value(&preview.static_stats).unwrap(),
            serde_json::to_value(&actor.static_stats).unwrap()
        );
        assert_eq!(preview.initial_energy, actor.initial_energy);
        assert_eq!(preview.initial_hp, actor.initial_hp);
    }
    assert_eq!(
        party.active_actor_index,
        compiled.request.active_actor_index
    );
}

#[test]
fn invalid_talents_report_the_owning_declaration_without_a_partial_party() {
    for (fields, message) in [
        ("", "requires talent"),
        ("talent=1,2", "one level or four"),
        ("talent=1,2,3", "one level or four"),
        ("talent=1,2,3,4,5", "one level or four"),
        ("talent=1,2,3,0", "invalid purchased QTE level"),
        ("talent=1,2,3,1/2", "integer"),
        ("talent=6 talent=8", "duplicate"),
        ("talent=6 qte=6", "Unknown character parameter"),
    ] {
        let declaration = format!("zero char lvl=80/80 awakening=[] {fields};");
        let source = CONFIG.replace("active mint;", &format!("{declaration}\nactive mint;"));
        let response = inspect_response(&InspectionRequest { source });
        assert!(response.party.is_none());
        assert_eq!(response.diagnostics[0].loc.line, 5);
        assert!(
            response.diagnostics[0]
                .message
                .to_lowercase()
                .contains(&message.to_lowercase()),
            "{:?}",
            response.diagnostics
        );
    }
}

#[test]
fn inspection_checks_each_purchase_at_its_value_before_rotation() {
    for (fields, name) in [
        ("talent=8,8,8,4", "Normal"),
        ("talent=4,8,4,4", "Skill"),
        ("talent=4,4,8,4", "Ultimate"),
        ("talent=4,4,4,8", "QTE"),
    ] {
        let declaration = format!("akane char lvl=50/50 awakening=[] {fields};");
        let source = CONFIG.replace(
            "active mint;",
            &format!("{declaration}\nactive mint; mint attack;"),
        );
        let inspected = inspect_response(&InspectionRequest {
            source: source.clone(),
        });
        let compiled = super::source::compile_response(&SourceRequest {
            source,
            limits: Default::default(),
        });
        assert!(
            inspected.party.is_none() && compiled.party.is_none() && compiled.compiled.is_none()
        );
        for diagnostic in [&inspected.diagnostics[0], &compiled.diagnostics[0]] {
            let loc = &diagnostic.loc;
            assert_eq!(
                (loc.line, loc.column, loc.length),
                (5, declaration.find('8').unwrap() + 1, 1)
            );
            assert!(
                diagnostic.message.contains(&format!("{name} level 8")),
                "{diagnostic:?}"
            );
        }
    }
}

#[test]
fn rotation_compilation_failure_preserves_party_but_invalid_configuration_does_not() {
    let source = format!("{CONFIG}wait(-1);");
    let response = compile_response(&SourceRequest {
        source: source.clone(),
        limits: Default::default(),
    });
    assert!(response.compiled.is_none());
    assert!(response.party.is_some());
    assert_eq!(response.diagnostics[0].loc.line, 6);
    assert!(compile_scenario(&source, Default::default()).is_err());
    let inspected = inspect_response(&InspectionRequest { source });
    assert!(inspected.diagnostics.is_empty());
    assert!(inspected.party.is_some());
    for source in [
        CONFIG.replace("lvl=80/80", "lvl=81/80"),
        CONFIG.replace("atk=10.1", "atk=1/0"),
    ] {
        let response = inspect_response(&InspectionRequest { source });
        assert!(response.party.is_none());
        assert!(!response.diagnostics.is_empty());
    }
}

#[test]
fn public_diagnostics_keep_codes_lines_columns_and_utf16_ranges() {
    for (tail, code, column) in [
        ("@", DiagnosticCode::Lexical, 1),
        ("wait(1 2);", DiagnosticCode::Syntax, 8),
        ("other attack;", DiagnosticCode::Binding, 1),
    ] {
        let source = format!("# 🦀\r\n{CONFIG}{tail}");
        let response = compile_response(&SourceRequest {
            source: source.clone(),
            limits: Default::default(),
        });
        assert!(response.compiled.is_none());
        assert!(response.party.is_none());
        let diagnostic = &response.diagnostics[0];
        assert_eq!(diagnostic.code, code);
        assert_eq!((diagnostic.loc.line, diagnostic.loc.column), (7, column));
        let offset = source.find(tail).unwrap();
        assert_eq!(
            diagnostic.loc.offset,
            source[..offset].encode_utf16().count() + column - 1
        );
        assert!(diagnostic.loc.length > 0);
        let encoded = serde_json::to_value(diagnostic).unwrap();
        assert_eq!(encoded["loc"]["line"], 7);
    }
}

#[test]
fn inspection_rejects_oversized_party_and_accepts_more_than_four_dummies() {
    let actors = ["mint", "sakiri", "zero", "iroi", "adler"]
        .into_iter()
        .map(|name| format!("{name} char lvl=80/80 awakening=0 talent=1;\n"))
        .collect::<String>();
    let source = format!("options duration=20;\n{actors}target hp=1 def=0 resist%=0; active mint;");
    let response = inspect_response(&InspectionRequest { source });
    assert!(response.party.is_none());
    assert_eq!(response.diagnostics[0].loc.line, 6);
    assert!(response.diagnostics[0].message.contains("four actors"));
    let source = CONFIG.replace(
        "active mint;",
        &format!("{}active mint;", "target hp=1 def=0 resist%=0;\n".repeat(4)),
    );
    let response = inspect_response(&InspectionRequest { source });
    assert!(response.party.is_some(), "{:?}", response.diagnostics);
    assert!(response.diagnostics.is_empty());
}
