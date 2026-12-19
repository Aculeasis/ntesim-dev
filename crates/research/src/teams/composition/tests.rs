use super::*;

fn load_data() -> (Value, String) {
    let coverage = ntesim_data::character::released_inventory();
    let csv = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/mint-variant.csv"
    ))
    .to_string();
    (coverage, csv)
}

#[test]
fn enumeration_yields_exact_14950_compositions_and_published_variants() {
    let (coverage, csv) = load_data();
    let report = enumerate_compositions(&coverage, &csv).unwrap();

    assert_eq!(report.total_characters, 26);
    assert_eq!(report.total_compositions, 14950);
    assert_eq!(report.published_variants_count, 1);
    assert_eq!(report.matched_published_compositions, 1);
    assert_eq!(report.unconventional_compositions, 14949);
    assert_eq!(report.distinct_archetypes_count, 1);
    let matched = report
        .compositions
        .iter()
        .filter(|row| row.is_published_variant)
        .collect::<Vec<_>>();
    assert_eq!(matched.len(), 1);
    assert_eq!(
        matched[0].matched_variant.as_ref().unwrap().archetype,
        "Mint Hyper"
    );
    assert_eq!(report.status, "INCOMPLETE");
    assert_eq!(report.quality, Quality::Incomplete);
    assert!(!report.game_dps_computed);
    assert!(!report.acceptance_ready);

    assert_eq!(
        report.compositions[0].composition,
        "adler+akane+aurelia+baicang"
    );
    assert_eq!(report.compositions[0].index, 1);
    assert_eq!(
        report.compositions[14949].composition,
        "shinku+skia+zankou+zero"
    );
    assert_eq!(report.compositions[14949].index, 14950);

    let csv_text = generate_csv(&report);
    let lines: Vec<&str> = csv_text.lines().collect();
    assert_eq!(lines.len(), 14951);
    assert_eq!(
        lines
            .iter()
            .skip(1)
            .map(|line| line.split(',').next().unwrap())
            .collect::<Vec<_>>(),
        report
            .compositions
            .iter()
            .map(|row| row.composition.as_str())
            .collect::<Vec<_>>(),
    );
    assert_eq!(
        lines[0],
        "composition,status,dps_1_real120,dps_4_real120,dps_1_mode120,dps_4_mode120,dps_no_break,reason,rotation_search_performed"
    );
    assert_eq!(
        lines[1],
        "adler+akane+aurelia+baicang,INCOMPLETE,,,,,,timings; energy; hit geometry; kit adapters; Global applicability,False"
    );
}

#[test]
fn composition_csv_rejects_unknown_duplicate_and_malformed_variants() {
    let (coverage, csv) = load_data();
    for invalid in [
        csv.replacen("mint", "Mint", 1),
        csv.replacen("mint", "not-a-character", 1),
        "archetype,tier,slot1,slot2,slot3,slot4\nDuplicate,T0,mint,mint,zero,iroi".into(),
        "wrong,header".into(),
        "archetype,tier,slot1,slot2,slot3,slot4\nShort,T0,mint".into(),
        "archetype,tier,slot1,slot2,slot3,slot4\n".into(),
    ] {
        assert!(
            enumerate_compositions(&coverage, &invalid).is_err(),
            "{invalid}"
        );
    }
}
