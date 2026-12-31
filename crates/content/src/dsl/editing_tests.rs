use super::{editing::*, *};
use serde_json::json;

#[test]
fn combat_modifier_edits_preserve_zero_overrides_comments_and_flattened_setup() {
    let source = "# kept\noptions stop=victory;\n\
        mint char lvl=80/80 awakening=0 talent=8;\n\
        mint add stats hp=100 resist_pen%=0.1; # first\n\
        mint add stats resist_pen%=0.15 mental_pen%=0; # second\n\
        target hp=10000000 def=0 resist%=0.2; active mint; mint attack;";
    let mut build = json!({
        "slot":0, "level":80, "max_level":80, "awakening":[],
        "talent_levels":[8,8,8], "purchased_qte_level":8,
        "additive_stats":{
            "hp":"100/1", "resistance_penetration":"1/4",
            "mental_penetration":"0/1", "burst_damage_bonus":"3/10",
            "summon_damage_bonus":"3/20"
        }
    });
    let edit = |source: &str, build: &serde_json::Value| {
        build_edit::edit(source, &serde_json::from_value(build.clone()).unwrap()).unwrap()
    };
    let changed = edit(source, &build);
    for kept in ["# kept", "# first", "# second", "active mint; mint attack;"] {
        assert!(changed.contains(kept));
    }
    assert_eq!(changed.matches("mint add stats").count(), 1);
    assert!(changed.contains("mental_pen%=0"));
    assert!(changed.contains("burst_dmg%=0.3"));
    assert_eq!(edit(&changed, &build), changed);
    let program = crate::simulation::PreparedSourceScenario::new(
        &changed,
        Default::default(),
        &ntesim_core::execution::ExecutionLimits::default(),
    )
    .unwrap();
    let flat = program.flatten(0, true).unwrap();
    assert!(flat.verification.verified);
    let compiled = compiler::compile_scenario(&flat.source, Default::default()).unwrap();
    assert!(
        compiled.request.actors[0]
            .static_stats
            .combat_modifiers
            .channel_penetration
            .contains_key("MENTAL")
    );
    build["additive_stats"]
        .as_object_mut()
        .unwrap()
        .remove("mental_penetration");
    let cleared = edit(&changed, &build);
    assert!(!cleared.contains("mental_pen%"));
    let compiled = compiler::compile_scenario(&cleared, Default::default()).unwrap();
    assert_eq!(
        compiled.request.actors[0]
            .static_stats
            .combat_modifiers
            .penetration("MENTAL")
            .unwrap(),
        crate::simulation::ExactFraction::new(1, 4).unwrap(),
    );
}

#[test]
fn numeric_form_inputs_preserve_exact_integer_and_microsecond_boundaries() {
    for (name, input, expected) in [
        ("duration", "1e-6", json!(0.000001)),
        ("duration", ".5", json!(0.5)),
        ("input_delay", "20.125", json!(20_125)),
        ("input_delay", "0", json!(0)),
        ("input_delay", "", json!(null)),
        ("swap_delay", "60.375", json!(60_375)),
        ("swap_delay", " ", json!(null)),
        ("iteration", "1e3", json!(1000)),
        ("seed", "9007199254740991", json!(9_007_199_254_740_991u64)),
    ] {
        assert_eq!(parse_option_input(name, input).unwrap(), expected);
    }
    for (name, input) in [
        ("duration", "0.0000001"),
        ("input_delay", "0.0001"),
        ("input_delay", "-1"),
        ("swap_delay", "0.0001"),
        ("swap_delay", "-1"),
        ("seed", "1.00000000000000001"),
        ("seed", "-1"),
        ("iteration", ""),
        ("seed", "9007199254740992"),
    ] {
        assert!(parse_option_input(name, input).is_err(), "{name}={input}");
    }
}

#[test]
fn option_edits_preserve_comments_crlf_rotation_and_unicode_ranges() {
    let source = format!(
        "# 😀\r\n{}",
        include_str!("../../../../presets/studio/s1.nte").replace('\n', "\r\n")
    );
    let changes = serde_json::from_value(json!({"duration":21.000001,"iteration":7})).unwrap();
    let edited = edit_options(&source, &changes).unwrap();
    assert_eq!(
        edited,
        source
            .replace("iteration=1000", "iteration=7")
            .replace("duration=20", "duration=21.000001")
    );
}

#[test]
fn edited_microsecond_options_stay_decimal_source_literals() {
    let source = include_str!("../../../../presets/studio/s1.nte");
    // Keep a sufficiently long horizon for this preset; the seed exercises exponent normalization.
    let changes = serde_json::from_value(json!({"seed":1e3})).unwrap();
    let edited = edit_options(source, &changes).unwrap();
    assert!(edited.contains("seed=1000"));
    assert!(parse_nte(&edited).is_ok());
}

#[test]
fn settings_delays_are_exact_and_clear_removes_only_the_requested_delay() {
    let source = include_str!("../../../../presets/studio/s1.nte");
    let defaults =
        serde_json::from_value(json!({"input_delay": null, "swap_delay": null})).unwrap();
    assert_eq!(edit_options(source, &defaults).unwrap(), source);
    let set = serde_json::from_value(json!({"input_delay": 20_125, "swap_delay": 60_375})).unwrap();
    let edited = edit_options(source, &set).unwrap();
    assert_eq!(
        edited,
        source.replace(
            "seed=42;",
            "seed=42 input_delay=20.125ms swap_delay=60.375ms;"
        )
    );
    let (_, config) = super::inspection::prepare(&edited).unwrap();
    assert_eq!(config.options.input_delay_us, 20_125);
    assert_eq!(config.options.swap_delay_us, 60_375);
    let old_units = edited
        .replace("20.125ms", "20125us")
        .replace("60.375ms", "60375us");
    assert_eq!(edit_options(&old_units, &set).unwrap(), edited);
    for (name, literal) in [("input_delay", "20.125ms"), ("swap_delay", "60.375ms")] {
        let clear = serde_json::from_value(json!({(name): null})).unwrap();
        let zero = serde_json::from_value(json!({(name): 0})).unwrap();
        let zeroed = edited.replace(literal, "0ms");
        let expected = edited.replace(&format!("{name}={literal}"), "");
        assert_eq!(edit_options(&edited, &zero).unwrap(), zeroed);
        for variant in [&edited, &zeroed] {
            assert_eq!(edit_options(variant, &clear).unwrap(), expected);
        }
        let invalid = serde_json::from_value(json!({(name): 1.25, "seed": 7})).unwrap();
        assert!(edit_options(source, &invalid).is_err());
    }
    let set = serde_json::from_value(json!({"input_delay": 1, "swap_delay": 20_000})).unwrap();
    assert_eq!(
        edit_options(source, &set).unwrap(),
        source.replace("seed=42;", "seed=42 input_delay=0.001ms swap_delay=20ms;")
    );
}

#[test]
fn settings_edit_live_and_invalid_rotation_drafts_without_execution() {
    let prefix = "# 😀\r\noptions duration=(10+10) seed=1+1; mint char lvl=80/80 awakening=0 talent=1; target hp=1000000 def=0 resist%=0; active mint;";
    for rotation in ["while 1 {}", "wait(-1);", "while .time<10 {mint attack;}"] {
        let source = format!("{prefix}\r\n{rotation}");
        let changes = serde_json::from_value(json!({"duration":20,"seed":3})).unwrap();
        let edited = edit_options(&source, &changes).unwrap();
        assert_eq!(edited, source.replace("seed=1+1", "seed=3"));
        let changes = serde_json::from_value(json!({"duration":null,"stop":"victory"})).unwrap();
        let victory = edit_options(&edited, &changes).unwrap();
        assert!(victory.contains("stop=victory"));
        assert!(!victory.contains("duration="));
        assert!(victory.ends_with(rotation));
        let (_, config) = super::inspection::prepare(&victory).unwrap();
        assert!(!config.options.duration_specified);
        // Removing duration while retaining time-stop is still invalid.
        assert!(
            edit_options(
                &source,
                &serde_json::from_value(json!({"duration":null})).unwrap()
            )
            .is_err()
        );
    }
}

#[test]
fn settings_edit_allows_switching_stop_to_victory_with_duration_preserved() {
    let source = "options duration=120 stop=time; mint char lvl=80/80 awakening=0 talent=1; target hp=1000 def=0 resist%=0; active mint;";
    let changes = serde_json::from_value(json!({"duration": 120, "stop": "victory"})).unwrap();
    let edited = edit_options(source, &changes).unwrap();
    assert!(edited.contains("stop=victory"));
    assert!(edited.contains("duration=120"));
    let (_, config) = super::inspection::prepare(&edited).unwrap();
    assert_eq!(
        config.options.stop,
        crate::simulation::GameStopPolicy::Victory
    );
    assert_eq!(config.options.relative_duration_us, 120_000_000);
    assert!(config.options.duration_specified);
}

#[test]
fn build_edit_keeps_unchanged_stat_expressions_when_merging_additions() {
    let source = "options duration=30;
        const rolls=4;
        nanally char lvl=80/80 awakening=0 talent=8;
        nanally add stats atk=120 cr%=rolls * 0.1 cd%=1.16; # first
        const piece=150;
        nanally add stats atk=piece * # two pieces
            2;
        target hp=100000000 def=1080 resist%=0.2; active nanally; nanally attack;";
    let build = serde_json::from_value(json!({
        "slot":0, "level":80, "max_level":80, "awakening":[],
        "talent_levels":[8,8,8], "purchased_qte_level":8, "weapon":null, "set":null,
        "additive_stats":{"atk":"420/1", "crit_rate":"2/5", "crit_damage_bonus":"63/50"}
    }))
    .unwrap();
    let edited = build_edit::edit(source, &build).unwrap();
    assert_eq!(edited.matches("nanally add stats").count(), 1);
    assert_eq!(edited.matches("# two pieces").count(), 1);
    assert!(edited.contains("# first"));
    let updated = edited
        .replace("piece=150", "piece=180")
        .replace("rolls=4", "rolls=3");
    let (_, config) = inspection::prepare(&updated).unwrap();
    let party = inspection::PartyInspection::from_configuration(&config);
    assert_eq!(
        json!(party.actors[0].additive_stats),
        json!({"atk":"480/1", "crit_rate":"3/10", "crit_damage_bonus":"63/50"})
    );
}

#[test]
fn build_edit_keeps_unedited_talent_expressions_live() {
    let source = "# 😀\r\noptions duration=30; const base=8;
        nanally char lvl=80/80 awakening=[] talent=base;
        target hp=1000000000 lvl=80 resist%=0.2; active nanally; while 1 { nanally attack; }";
    let edit = |s: &str, skill: u32| {
        let build = serde_json::from_value(json!({
            "slot":0, "level":80, "max_level":80, "awakening":[], "additive_stats":{},
            "talent_levels":[8,skill,8], "purchased_qte_level":8
        }))
        .unwrap();
        build_edit::edit(s, &build).unwrap()
    };
    let expanded = edit(source, 9);
    assert_eq!(
        expanded,
        source.replace("talent=base", "talent=base,9,base,base")
    );
    assert_eq!(edit(&expanded, 8), source);

    for (field, support) in [
        ("base + # keep this comment\n 0", 7),
        ("(base + 0),8,base # keep this comment\n,8", 8),
    ] {
        let edited = edit(
            &source.replace("talent=base", &format!("talent={field}")),
            9,
        );
        assert_eq!(edited.matches("# keep this comment").count(), 1);
        let (_, config) = inspection::prepare(&edited.replace("base=8", "base=7")).unwrap();
        let party = inspection::PartyInspection::from_configuration(&config);
        assert_eq!(party.actors[0].talent_levels, [7, 9, 7]);
        assert_eq!(party.actors[0].purchased_qte_level, support);
    }
}

#[test]
fn build_edit_preserves_unrelated_source_and_verifies_gear() {
    let source = "# 😀\r\noptions duration=5;\r\nnanally char lvl=80/80 awakening=0 talent=8 +params=[start_energy=0]; # character note\r\nnanally add stats atk=100;\r\ntarget hp=1000000 def=0 resist%=0; active nanally; while 1 { nanally attack; }";
    let mut build = json!({"slot":0,"additive_stats":{"atk":"100/1"},"level":80,"max_level":80,"awakening":[1,3],"talent_levels":[7,8,8],"purchased_qte_level":6,"weapon":{"id":"weapon:fork_tigertally","refinement":1,"level":80,"max_level":80},"set":{"id":"set:Suit5","count":2}});
    let apply = |s: &str, b: &serde_json::Value| {
        build_edit::edit(s, &serde_json::from_value(b.clone()).unwrap())
    };
    let mut support_only = json!({
        "slot":0, "level":80, "max_level":80, "awakening":[], "additive_stats":{"atk":"100/1"},
        "talent_levels":[8,8,8], "purchased_qte_level":7
    });
    let expanded = apply(source, &support_only).unwrap();
    assert_eq!(expanded, source.replace("talent=8", "talent=8,8,8,7"));
    support_only["purchased_qte_level"] = json!(8);
    assert_eq!(apply(&expanded, &support_only).unwrap(), source);
    let explicit = source.replace("talent=8", "talent=8,8,8,8");
    assert_eq!(apply(&explicit, &support_only).unwrap(), explicit);

    let equipped = apply(source, &build).unwrap();
    assert!(equipped.contains("awakening=[1,3] talent=7,8,8,6 +params=[start_energy=0]; # character note\r\nnanally add weapon=fork_tigertally refine=1 lvl=80/80;\r\nnanally add cartridge=streetboxer count=2;"));
    assert!(equipped.ends_with(source.split_once("# character note").unwrap().1));
    build["weapon"]["refinement"] = json!(2);
    assert_eq!(
        apply(&equipped, &build).unwrap(),
        equipped.replace("refine=1", "refine=2")
    );
    build["weapon"] = json!(null);
    build["set"] = json!(null);
    assert!(!apply(&equipped, &build).unwrap().contains("add weapon"));
    let repeated = source.replace("atk=100;", "atk=20*3 cd%=0; # first\r\nnanally add stats atk=40; # second\r\nmint char lvl=80/80 awakening=0 talent=1; mint add stats hp=0;");
    build["additive_stats"] = json!({"atk":"100/1", "crit_damage_bonus":"0/1"});
    let unchanged = apply(&repeated, &build).unwrap();
    assert!(unchanged.contains("atk=20*3 cd%=0; # first\r\nnanally add stats atk=40; # second"));
    build["additive_stats"] = json!({"atk":"1/3", "crit_damage_bonus":"11/10", "hp":"0/1"});
    let merged = apply(&unchanged, &build).unwrap();
    assert_eq!(merged.matches("nanally add stats").count(), 1);
    assert!(merged.contains("nanally add stats atk=1/3 cd%=1.1 hp=0; # first"));
    assert!(merged.contains("# second"));
    assert_eq!(apply(&merged, &build).unwrap(), merged);
    build["additive_stats"] = json!({});
    let cleared = apply(&merged, &build).unwrap();
    assert!(!cleared.contains("nanally add stats"));
    assert!(cleared.contains("mint add stats hp=0;"));
    let empty = cleared.replace("# first", "nanally add stats; # first");
    assert_eq!(
        apply(&empty, &build).unwrap(),
        cleared.replace("# first", " # first")
    );
    build["additive_stats"] = json!({"hp":"0/1"});
    assert!(
        apply(&cleared, &build)
            .unwrap()
            .contains("nanally add stats hp=0;")
    );
    build["additive_stats"] = json!({"bogus":"0/1"});
    assert!(apply(&merged, &build).is_err());
    build["additive_stats"] = json!({"atk":"100/1"});
    build["purchased_qte_level"] = json!(100);
    assert!(apply(&equipped, &build).is_err());
}

#[test]
fn weapon_choices_follow_the_wearer_independently_of_arc_inputs() {
    let source = "options duration=5;
        nanally char lvl=80/80 awakening=0 talent=8;
        nanally add weapon=fork_tigertally refine=1;
        hotori char lvl=80/80 awakening=0 talent=8;
        target hp=1000000 def=0 resist%=0; active nanally;
        while 1 { if .nanally.arc.ready { nanally arc; } hotori attack; }";
    let choices = build_edit::weapon_choices(source, 0).unwrap();
    assert_eq!(choices.ranks["weapon:fork_tigertally"], "S");
    assert_eq!(choices.ranks["weapon:fork_prokaryon"], "B");
    let other = build_edit::weapon_choices(source, 1).unwrap();
    assert!(!other.ranks.contains_key("weapon:fork_tigertally"));
    let no_arc = source.replace("nanally arc;", "nanally attack;");
    let all = build_edit::weapon_choices(&no_arc, 0).unwrap();
    assert_eq!(choices.ranks, all.ranks);
    let changed = source.replace("fork_tigertally", "fork_prokaryon");
    assert_eq!(
        build_edit::weapon_choices(&changed, 0).unwrap().ranks,
        all.ranks
    );
    assert!(all.ranks.values().any(|rank| *rank == "A"));
    assert!(build_edit::weapon_choices(source, 2).is_err());
}

#[test]
fn party_stats_stay_separate_when_personal_builds_are_edited_or_cleared() {
    let shared = "party add stats cr%=0.02*2 hp=150; # real estate\r\n";
    let source = format!(
        "# 😀\r\noptions duration=5 puka=1;\r\n{shared}\
        mint char lvl=80/80 awakening=0 talent=8;\r\n\
        mint add stats cr%=0.30 hp=50;\r\n\
        adler char lvl=80/80 awakening=0 talent=8;\r\n\
        target hp=10000000 def=0 resist%=0; active mint; while 1 {{}}"
    );
    let inspect = |s: &str| {
        let (_, config) = inspection::prepare(s).unwrap();
        inspection::PartyInspection::from_configuration(&config)
    };
    let original = inspect(&source);
    let actor = &original.actors[0];
    let mut build = json!({
        "slot": actor.slot, "level": actor.level, "max_level": actor.max_level,
        "awakening": actor.awakening, "talent_levels": actor.talent_levels,
        "purchased_qte_level": actor.purchased_qte_level, "weapon": actor.weapon,
        "set": actor.set, "additive_stats": actor.additive_stats,
    });
    assert_eq!(
        build["additive_stats"],
        json!({"crit_rate":"3/10","hp":"50/1"})
    );
    let apply = |s: &str, build: &serde_json::Value| {
        build_edit::edit(s, &serde_json::from_value(build.clone()).unwrap()).unwrap()
    };
    assert_eq!(apply(&source, &build), source);
    build["talent_levels"] = json!([7, 8, 8]);
    build["additive_stats"] = json!({"crit_rate":"1/5","hp":"100/1"});
    let edited = apply(&source, &build);
    assert!(edited.contains(shared));
    let party = inspect(&edited);
    assert_eq!(
        party.actors[0].static_stats.crit_rate,
        ntesim_core::formula::Ratio {
            numerator: 291,
            denominator: 1000
        }
    );
    assert_eq!(
        party.actors[1].build_decomposition,
        original.actors[1].build_decomposition
    );
    assert_eq!(apply(&edited, &build), edited);
    build["additive_stats"] = json!({});
    let cleared = apply(&edited, &build);
    assert!(cleared.contains(shared));
    assert!(!cleared.contains("mint add stats"));
    let actor = &inspect(&cleared).actors[0];
    assert!(actor.additive_stats.is_empty());
    assert_eq!(
        actor.static_stats.crit_rate,
        ntesim_core::formula::Ratio {
            numerator: 91,
            denominator: 1000
        }
    );
}

#[test]
fn zero_gender_is_optional_unique_and_preserved_by_build_edits() {
    let source = "options duration=5; zero char lvl=80/80 awakening=0 talent=8; target hp=1000000 def=0 resist%=0; active zero;";
    let build = json!({"slot":0,"additive_stats":{},"level":80,"max_level":80,"awakening":[],"talent_levels":[7,8,8],"purchased_qte_level":8});
    let edit = |s: &str, b: &serde_json::Value| {
        build_edit::edit(s, &serde_json::from_value(b.clone()).unwrap()).unwrap()
    };
    let inspect = |s: &str| {
        let (_, config) = inspection::prepare(s).unwrap();
        json!(inspection::PartyInspection::from_configuration(&config).actors[0])
    };
    assert!(inspect(&edit(source, &build)).get("gender").is_none());
    for authored in [
        "",
        " gender=male",
        " gender=male start_hp%=0.5",
        " +params=[start_energy=0,gender=male,start_cycle=1]",
    ] {
        let original = source.replace("talent=8;", &format!("talent=8{authored};"));
        let mut female = build.clone();
        female["gender"] = json!("female");
        let edited = edit(&original, &female);
        assert_eq!(inspect(&edited)["gender"], "female");
        assert_eq!(edited.matches("gender=").count(), 1);
        assert_eq!(edit(&edited, &build), edited);
        if authored.contains("start_hp%") {
            assert!(edited.contains("gender=female start_hp%=0.5"));
        }
        if authored.contains("params") {
            assert!(edited.contains("+params=[start_energy=0,gender=female,start_cycle=1]"));
        }
    }
    for field in [
        "gender=unknown",
        "gender=1",
        "gender=male +params=[gender=female]",
    ] {
        assert!(
            inspection::prepare(&source.replace("talent=8;", &format!("talent=8 {field};")))
                .is_err()
        );
    }
    let male = source.replace("talent=8;", "talent=8 gender=male;");
    assert!(inspection::prepare(&male.replace("zero", "mint")).is_err());
    assert!(
        inspection::prepare(&male.replace(
            "target",
            "zero char lvl=80/80 gender=female awakening=6 talent=9,10,10,8; target"
        ))
        .is_err()
    );
}
