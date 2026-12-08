use super::*;

#[test]
fn fireflies_hypotheses_require_exact_strict_acceptance() {
    let mut request = sample_s1_request();
    for (id, description) in [
        (
            crate::sets::fireflies::hit::TEAM_HIT_HYPOTHESIS_ID.as_str(),
            crate::sets::fireflies::hit::TEAM_HIT_HYPOTHESIS_ID.description(),
        ),
        (
            crate::sets::fireflies::hit::ALL_IN_RANGE_HYPOTHESIS_ID.as_str(),
            crate::sets::fireflies::hit::ALL_IN_RANGE_HYPOTHESIS_ID.description(),
        ),
    ] {
        let mut resolved = BTreeMap::new();
        crate::runtime_api::record_hypothesis(&request, &mut resolved, id, description).unwrap();
        assert_eq!(resolved[id], description);

        request
            .model_assumptions
            .insert(id.into(), description.into());
        let mut resolved = BTreeMap::new();
        crate::runtime_api::record_hypothesis(&request, &mut resolved, id, description).unwrap();
        crate::simulation::validate_model_assumptions(&request).unwrap();
        assert_eq!(resolved[id], description);

        request
            .model_assumptions
            .insert(id.into(), "mismatched hypothesis".into());
        let mismatch =
            crate::runtime_api::record_hypothesis(&request, &mut BTreeMap::new(), id, description)
                .unwrap_err();
        assert!(mismatch.contains("conflicting reached model hypothesis"));
        request.model_assumptions.remove(id);
    }
}

#[test]
fn hit_assumptions_preserve_packet_overrides_and_validate_later_callbacks() {
    use crate::runtime_api::{HitAssumptions, HypothesisRecorder};
    use crate::sets::fireflies::hit::{
        ALL_IN_RANGE_HYPOTHESIS_ID as RANGE, TEAM_HIT_HYPOTHESIS_ID as HIT,
    };

    let mut request = sample_s1_request();
    request.model_assumptions.remove(HIT.as_str());
    let mut reached = HitAssumptions::default();
    reached.record_known(&request, HIT).unwrap();
    reached.record_known(&request, RANGE).unwrap();
    reached.set_packet(HIT.as_str(), "packet description");
    assert!(reached.record_known(&request, HIT).is_err());
    reached.set_packet(HIT.as_str(), HIT.description());
    reached.record_known(&request, HIT).unwrap();
    let mut expected = [
        (HIT.as_str(), HIT.description()),
        (RANGE.as_str(), RANGE.description()),
    ];
    expected.sort();
    assert_eq!(reached.ordered_pairs().collect::<Vec<_>>(), expected);
    request
        .model_assumptions
        .insert(HIT.as_str().into(), "conflict".into());
    assert!(reached.record_known(&request, HIT).is_err());
}
