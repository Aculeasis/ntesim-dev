use super::*;

#[test]
fn full_layout_reaches_the_cell_bound_for_each_released_pair() {
    for character in ntesim_data::character::definitions()
        .iter()
        .filter(|c| c.released)
    {
        let console = data::console(character.slug).unwrap();
        for set in SETS {
            let required = data::required(set.native_id).unwrap();
            let pieces = pack(&console, required).unwrap();
            let mut covered = 0;
            for piece in &pieces {
                assert_eq!(covered & piece.mask, 0);
                assert_eq!(piece.mask.count_ones() as usize, piece.shape.cells().len());
                covered |= piece.mask;
            }
            assert_eq!(covered, board_mask(console.board));
            assert_eq!(covered.count_ones(), 20);
            let mut extra: Vec<_> = pieces.iter().map(|p| p.shape).collect();
            for shape in required {
                extra.remove(extra.iter().position(|&s| s == shape).unwrap());
            }
            let mut sizes: Vec<_> = extra.iter().map(|s| s.cells().len()).collect();
            sizes.sort_unstable();
            // The four required shapes leave eight cells. No additional
            // matching module could fit after these choices.
            assert_eq!(
                sizes,
                if console.size == 2 {
                    vec![2; 4]
                } else {
                    vec![2, 3, 3]
                }
            );
        }
    }
}

#[test]
fn shadow_creed_forces_two_fours_and_limits_haniels_specialization() {
    let report = plan("haniel", "shadowcreed", Some("support"), Some("atk")).unwrap();
    assert_eq!(report["counts"], json!({"II":3, "III":2, "IV":2}));
    let stats = &report["stats"];
    assert_eq!(stats["specialization"]["bonus"], "0.2");
    assert_eq!(stats["useful_lines"], 17);
    assert_eq!(
        stats["add_stats"],
        "haniel add stats atk=420 atk%=0.95 cr%=0.3 dmg%=0.1 hp=5600;"
    );
}

#[test]
fn authored_stats_include_only_requested_components() {
    let nitsa = plan("nitsa", "lostradiance", None, None).unwrap();
    assert_eq!(
        nitsa["stats"]["add_stats"],
        "nitsa add stats atk=420 atk%=0.375 hp=5600;"
    );
    let base = plan("nanally", "lostradiance", None, None).unwrap();
    assert_eq!(
        base["stats"]["add_stats"],
        "nanally add stats atk=420 cr%=0.3 hp=5600;"
    );
    assert!(base["stats"]["useful_lines"].is_null());
    let elyms = plan("elyms", "lostradiance", Some("crit"), Some("cd")).unwrap();
    assert_eq!(elyms["stats"]["specialization"]["bonus"], "0.32");
    assert_eq!(elyms["stats"]["useful_lines"], 17);
    assert_eq!(
        elyms["stats"]["add_stats"],
        "elyms add stats atk=420 cd%=1.2 cr%=0.62 dmg%=0.1 hp=5600;"
    );
    let zero = plan("zero", "speedyhedgehog", Some("ci"), Some("ci")).unwrap();
    assert_eq!(zero["stats"]["specialization"]["matching_modules"], 6);
    assert_eq!(
        zero["stats"]["add_stats"],
        "zero add stats atk=420 atk%=0.85 ci=360 cr%=0.1 dmg%=0.1 hp=5600;"
    );
}

#[test]
fn break_recipes_keep_the_cartridge_rolls_and_change_only_the_module_secondary() {
    for (recipe, secondary) in [("bi", "atk%"), ("hp-bi", "hp%")] {
        let report = plan("fadia", "tinybigadventure", Some(recipe), Some("bi")).unwrap();
        let stats = &report["stats"];
        assert_eq!(report["counts"], json!({"II":6, "III":0, "IV":2}));
        assert_eq!(stats["specialization"]["bonus"], "0.36");
        assert_eq!(
            stats["substats"],
            json!({"bi":"180", "cr%":"0.1", "dmg%":"0.1", (secondary):"0.25"})
        );
    }
}

#[test]
fn selectable_presets_apply_their_planned_console_stats() {
    use ntesim_content::dsl::{
        DeclarationKind, Script,
        evaluate::{Bindings, Evaluator},
        number::{ExactNumber, input_decimal},
        parse_nte,
    };
    use std::collections::BTreeMap;

    fn additions(script: &Script, name: &str) -> BTreeMap<String, ExactNumber> {
        let mut totals = BTreeMap::new();
        let mut evaluator = Evaluator::default();
        for declaration in &script.declarations {
            if let DeclarationKind::Stats { actor, pairs } = &declaration.kind
                && actor == name
            {
                for field in pairs {
                    let (key, expr) = (&field.key, &field.value);
                    let value = evaluator.evaluate(expr, &Bindings::default()).unwrap();
                    let total = totals
                        .entry(key.clone())
                        .or_insert_with(|| ExactNumber::from(0));
                    *total = total.add(value.number().unwrap()).unwrap();
                }
            }
        }
        totals
    }

    let studio = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../presets/studio");
    let manifest: Value =
        serde_json::from_slice(&std::fs::read(studio.join("index.json")).unwrap()).unwrap();
    for entry in manifest["scripts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["selectable"] == true)
    {
        let file = entry["file"].as_str().unwrap();
        let source = std::fs::read_to_string(studio.join(file)).unwrap();
        let script = parse_nte(&source).unwrap();
        for declaration in &script.declarations {
            let DeclarationKind::Character { actor: name, .. } = &declaration.kind else {
                continue;
            };
            let header = format!("# {name}: ");
            let header = source
                .lines()
                .find_map(|s| s.strip_prefix(&header))
                .unwrap();
            let (lines, rest) = header.split_once(" useful lines; recipe=").unwrap();
            let (recipe, main) = rest.split_once("; main=").unwrap();
            let (key, value) = main.strip_suffix('.').unwrap().split_once(':').unwrap();
            let cartridge = script
                .declarations
                .iter()
                .find_map(|d| match &d.kind {
                    DeclarationKind::Cartridge {
                        actor,
                        cartridge_id,
                        count: 4,
                        ..
                    } if actor == name => Some(cartridge_id),
                    _ => None,
                })
                .unwrap();
            let main = key.trim_end_matches('%');
            let report = plan(name, cartridge, Some(recipe), Some(main)).unwrap();
            let stats = &report["stats"];
            assert_eq!(
                stats["useful_lines"],
                lines.parse::<u32>().unwrap(),
                "{file} {name}"
            );
            let main_stats = stats["cartridge_main"].as_object().unwrap();
            let planned_value = main_stats.values().next().unwrap().as_str().unwrap();
            assert_eq!(
                input_decimal(value).unwrap(),
                input_decimal(planned_value).unwrap(),
                "{file} {name}"
            );

            let planned = parse_nte(stats["add_stats"].as_str().unwrap()).unwrap();
            let mut expected = additions(&planned, name);
            if name == "elyms" && cartridge == "speedyhedgehog" {
                // Three Type III modules trade CR for general damage to stay below the cap.
                let change = input_decimal("0.09").unwrap();
                expected.insert("cr%".into(), expected["cr%"].subtract(&change).unwrap());
                expected.insert("dmg%".into(), expected["dmg%"].add(&change).unwrap());
            }
            assert_eq!(additions(&script, name), expected, "{file} {name}");
        }
    }
}

#[test]
fn mental_and_psyche_cartridge_mains_use_distinct_damage_zones() {
    for (main, key) in [("mental", "mental%"), ("psyche", "psyche%")] {
        let report = plan("blackbird", "quietmanor", None, Some(main)).unwrap();
        let stats = &report["stats"];
        assert_eq!(stats["cartridge_main"], json!({ (key): "0.375" }));
        assert_eq!(
            stats["add_stats"],
            format!("blackbird add stats atk=420 cr%=0.16 hp=5600 {key}=0.375;")
        );
    }
}

#[test]
fn invalid_inputs_or_no_full_layout_return_errors() {
    assert!(plan("unknown", "shadowcreed", None, None).is_err());
    assert!(plan("mint", "unknown", None, None).is_err());
    assert!(plan("mint", "diabolos", None, Some("unknown")).is_err());
    assert!(plan("mint", "diabolos", Some("unknown"), None).is_err());
    let mut console = data::console("mint").unwrap();
    console.board = ["#####"; 5];
    assert!(pack(&console, data::required("Suit1").unwrap()).is_err());
}
