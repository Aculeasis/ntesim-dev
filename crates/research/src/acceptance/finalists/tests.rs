use super::*;
use crate::simulation::GameActorStaticStats;

fn test_actor_overrides(slugs: &[&str]) -> BTreeMap<String, ActorOverride> {
    let mut map = BTreeMap::new();
    for slug in slugs {
        let p = get_character_profile(slug).unwrap();
        map.insert(
            slug.to_string(),
            ActorOverride {
                weapon_id: Some(p.weapon_id.to_string()),
                weapon_tier: Some(p.weapon_tier),
                set_id: None,
                static_stats: GameActorStaticStats {
                    base_atk: p.base_atk,
                    atk: p.atk_ratio,
                    hp: p.hp,
                    base_hp: None,
                    hp_percent: Ratio::zero(),
                    hp_flat: Ratio::zero(),
                    def: p.def,
                    base_def: None,
                    def_percent: Ratio::zero(),
                    def_flat: Ratio::zero(),
                    crit_rate: Ratio {
                        numerator: 1,
                        denominator: 2,
                    },
                    crit_damage_bonus: Ratio {
                        numerator: 1,
                        denominator: 1,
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
                },
            },
        );
    }
    map
}

fn fixture_data() -> (Value, &'static str) {
    let coverage = ntesim_data::character::released_inventory();
    let variants = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/finalists.csv"
    ));
    (coverage, variants)
}

#[test]
fn thousand_seed_finalist_fits_all_default_timings_in_the_batch_budget() {
    let mut request: FinalistValidationRequest = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/validate-finalist.json"
    )))
    .unwrap();
    request.seeds = (42..1042).collect();
    request.timing_multipliers = default_timing_multipliers();
    let batch = evaluation::finalist_batch(&request);
    assert_eq!(batch.seeds, request.seeds);
    assert_eq!(batch.timing_multipliers.len(), 3);
    assert_eq!(batch.max_total_events, 1_000_000);
    assert_eq!(batch.max_events_per_run, 333);

    request.timing_multipliers.pop();
    assert_eq!(evaluation::finalist_batch(&request).max_events_per_run, 500);
}

#[test]
fn four_target_finalist_can_spend_more_than_500_events_per_run() {
    let (coverage, variants) = fixture_data();
    let team = ["hotori", "jiuyuan", "zero", "mint"];
    let mut request = FinalistValidationRequest {
        schema_version: 1,
        content_id: "ntesim-current".into(),
        composition: team.join("+"),
        scenario_kind: AcceptanceScenarioKind::FourTargetReal120,
        seeds: vec![101, 102],
        timing_multipliers: default_timing_multipliers(),
        research_crit: None,
        actor_overrides: test_actor_overrides(&team),
        baseline_damage: None,
        baseline_archetype: None,
    };
    let evaluate = |req: &FinalistValidationRequest| {
        evaluate_finalist(&coverage, variants, req, &ExecutionLimits::default())
    };
    let result = evaluate(&request).unwrap();
    assert_eq!(result.timing_summaries.len(), 3);
    assert!(
        result
            .timing_summaries
            .iter()
            .all(|summary| summary.count == 2)
    );
    assert!(result.all_invariants_passed && result.all_energy_conserved);

    // At 3,000 trials the common event allowance really is too small.
    request.seeds = (101..1101).collect();
    let error = evaluate(&request).unwrap_err();
    assert!(
        error.contains("seed 101") && error.contains("333 events"),
        "{error}"
    );
}

#[test]
fn finalist_evaluation_verifies_sustainability_timing_and_classification() {
    let (coverage, variants_csv) = fixture_data();

    let comp = "blackbird+daffodil+haniel+sakiri";
    let overrides = test_actor_overrides(&["blackbird", "daffodil", "haniel", "sakiri"]);

    let req = FinalistValidationRequest {
        schema_version: 1,
        content_id: "ntesim-current".into(),
        composition: comp.into(),
        scenario_kind: AcceptanceScenarioKind::SingleTargetReal120,
        seeds: vec![42, 43, 44, 45, 46],
        timing_multipliers: default_timing_multipliers(),
        research_crit: None,
        actor_overrides: overrides,
        baseline_damage: Some(100_000.0),
        baseline_archetype: Some("Blackbird Nova".into()),
    };

    let report =
        evaluate_finalist(&coverage, variants_csv, &req, &ExecutionLimits::default()).unwrap();

    assert_eq!(report.schema_version, 1);
    assert_eq!(report.report_kind, "validate-finalist-evaluation-v1");
    assert_eq!(report.status, "INCOMPLETE");
    assert!(!report.game_dps_computed);
    assert!(!report.acceptance_ready);
    assert!(report.is_published_variant);
    assert_eq!(
        report.classification,
        FinalistClassification::PublishedVariant
    );
    assert!(!report.resource_sustainable);
    assert!(!report.superiority_confirmed);
    assert!(report.all_invariants_passed);
    assert!(report.all_energy_conserved);
    assert_eq!(report.timing_summaries.len(), 3);
    assert!(report.nominal_mean_damage > 0.0);

    let unconv_comp = "chiz+lacrimosa+skia+nanally";
    let unconv_overrides = test_actor_overrides(&["chiz", "lacrimosa", "skia", "nanally"]);

    let unconv_req = FinalistValidationRequest {
        schema_version: 1,
        content_id: "ntesim-current".into(),
        composition: unconv_comp.into(),
        scenario_kind: AcceptanceScenarioKind::SingleTargetReal120,
        seeds: vec![10, 20, 30],
        timing_multipliers: default_timing_multipliers(),
        research_crit: None,
        actor_overrides: unconv_overrides,
        baseline_damage: Some(50_000.0),
        baseline_archetype: Some("Lacrimosa Quickswap".into()),
    };

    let unconv_report = evaluate_finalist(
        &coverage,
        variants_csv,
        &unconv_req,
        &ExecutionLimits::default(),
    )
    .unwrap();

    assert!(!unconv_report.is_published_variant);
    assert!(!unconv_report.resource_sustainable);
    assert!(!unconv_report.superiority_confirmed);
    assert_eq!(unconv_report.timing_summaries.len(), 3);
}

#[test]
fn explicit_empty_crit_policy_is_rejected_instead_of_replaced_and_nominal_timing_is_identified_by_value()
 {
    let (coverage, variants) = fixture_data();
    let mut request = FinalistValidationRequest {
        schema_version: 1,
        content_id: "ntesim-current".into(),
        composition: "mint+sakiri+zero+iroi".into(),
        scenario_kind: AcceptanceScenarioKind::SingleTargetReal120,
        seeds: vec![42],
        timing_multipliers: vec![
            Ratio {
                numerator: 11,
                denominator: 10,
            },
            Ratio {
                numerator: 1,
                denominator: 1,
            },
        ],
        research_crit: Some(ResearchCritPolicy {
            roll_policy: ResearchCritRollPolicy::IndependentPerTargetHitV1,
            eligible_effects: BTreeMap::new(),
            actor_sequences: BTreeMap::new(),
        }),
        actor_overrides: test_actor_overrides(&["mint", "sakiri", "zero", "iroi"]),
        baseline_damage: None,
        baseline_archetype: None,
    };
    assert!(
        evaluate_finalist(&coverage, variants, &request, &ExecutionLimits::default())
            .unwrap_err()
            .contains("eligibility")
    );
    request.research_crit = None;
    let report =
        evaluate_finalist(&coverage, variants, &request, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report.nominal_mean_damage,
        report.timing_summaries[1].mean_damage
    );
    assert_eq!(report.timing_summaries[0].multiplier_label, "11/10x");
    request.baseline_damage = Some(0.0);
    assert!(evaluate_finalist(&coverage, variants, &request, &ExecutionLimits::default()).is_err());
}
