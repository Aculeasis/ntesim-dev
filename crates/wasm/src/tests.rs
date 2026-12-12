mod cache;
mod combat;
mod source;
mod wire;

use super::*;
use ntesim_content::simulation::{self, GameScenarioProgramRequest, GameScenarioRequest};
use ntesim_core::execution::ExecutionLimits;
use serde::Serialize;
use serde_json::Value;

#[test]
fn version_reports_incomplete_and_cutoff() {
    let v = version_info();
    assert_eq!(v.content_id, "ntesim-current");
    assert_eq!(v.content_cutoff, "2026-10-04");
    assert_eq!(v.status, "INCOMPLETE");
    assert!(!v.game_dps_computed);
    assert_eq!(v.adapter, "ntesim-wasm");
    assert!(!v.build_started_at.is_empty());
    assert!(v.build_started_at.ends_with('Z'));
}

use serde_json::json;

#[test]
fn tabular_verification_dispatch_passes_all_cases() {
    let req = WasmTabularRequest { cases: None };
    let input = serde_json::to_vec(&req).unwrap();
    let report = dispatch_verify_tabular(&input).unwrap();
    assert_eq!(report.total_cases, 5);
    assert_eq!(report.passed_cases, 5);
    assert_eq!(report.failed_cases, 0);
    assert_eq!(report.documented_discrepancies.len(), 2);
}

#[test]
fn composition_enumeration_dispatch_matches_exact_14950() {
    let req = WasmCompositionRequest { variants_csv: None };
    let input = serde_json::to_vec(&req).unwrap();
    let report = dispatch_enumerate_compositions(&input).unwrap();
    assert_eq!(report.total_characters, 26);
    assert_eq!(report.total_compositions, 14950);
    assert_eq!(report.published_variants_count, 45);
    assert_eq!(report.unconventional_compositions, 14905);
}

#[test]
fn wasm_dispatch_wrappers_reject_unknown_fields() {
    assert!(
        serde_json::from_value::<WasmRotationRequest>(
            json!({"fixture":{},"rotation":"","seed":1,"seed_typo":2})
        )
        .is_err()
    );
    assert!(
        serde_json::from_value::<WasmBatchRequest>(
            json!({"scenario":{},"request":{},"request_typo":{}})
        )
        .is_err()
    );
    assert!(
        serde_json::from_value::<WasmTabularRequest>(json!({"cases":[],"cases_typo":[]})).is_err()
    );
    assert!(
        serde_json::from_value::<WasmCompositionRequest>(
            json!({"variants_csv":"","variants_typo":""})
        )
        .is_err()
    );
    assert!(
        serde_json::from_value::<WasmGameBatchRequest>(
            json!({"scenario":{},"start_seed":0,"count":1,"unknown":1})
        )
        .is_err()
    );
    assert!(
        serde_json::from_value::<WasmGameProgramBatchRequest>(
            json!({"program":{"request":{},"branches":[],"energy_waits":[]},"start_seed":0,"count":1,"unknown":1})
        )
        .is_err()
    );
}

#[test]
fn universal_invoke_separates_environment_metadata_from_core_data() {
    let envelope = json!({
        "action": "version",
        "payload": {}
    });
    let input = serde_json::to_vec(&envelope).unwrap();
    let resp = dispatch_invoke(&input).unwrap();
    assert_eq!(resp.status, "ok");
    assert_eq!(resp.action, "version");
    assert_eq!(resp.environment.adapter, "ntesim-wasm");
    assert!(!resp.environment.parity_verified);
    assert_eq!(resp.data["status"], "INCOMPLETE");
}

#[test]
fn universal_invoke_rejects_unknown_action() {
    let envelope = json!({
        "action": "unknown_action_xyz",
        "payload": {}
    });
    let input = serde_json::to_vec(&envelope).unwrap();
    assert!(dispatch_invoke(&input).is_err());
}

#[test]
fn actor_projection_dispatch_uses_shared_stats_and_rejects_missing_native_rules() {
    let request = json!({"content_id":"ntesim-current","character_id":"character:1019","level":80,"max_level":80,
        "weapon_id":"weapon:fork_lingganzhongjiezhe","weapon_level":80,"weapon_max_level":80,
        "refinement":5,"set_id":"set:Suit2","set_count":4,"base_overrides":{},
        "additive_stats":{"atk":"100/1","atk_percent":"1/2"}});
    let response = dispatch_invoke(
        &serde_json::to_vec(&json!({"action":"actor_projection","payload":request})).unwrap(),
    )
    .unwrap();
    assert_eq!(response.data["static_stats"]["base_atk"], 1151);
    assert_eq!(response.data["static_stats"]["atk"], json!("3653/2"));
    let mut invalid = request;
    invalid["additive_stats"]["unknown"] = json!("1/1");
    assert!(
        dispatch_invoke(
            &serde_json::to_vec(&json!({"action":"actor_projection","payload":invalid})).unwrap()
        )
        .is_err()
    );
}

fn research_request() -> GameScenarioRequest {
    let mut request: GameScenarioRequest = serde_json::from_slice(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../examples/research-crit.json"
    )))
    .unwrap();
    request.actors[0].talent_levels = Some([1, 2, 3]);
    request.actors[0].character_max_level = Some(80);
    request
}

#[test]
fn game_batch_dispatch_matches_individual_runs() {
    let request = research_request();
    let batch_req = WasmGameBatchRequest {
        scenario: request.clone(),
        start_seed: 100,
        count: 5,
    };
    let batch_input = serde_json::to_vec(&batch_req).unwrap();
    let batch_reports = dispatch_simulate_game_batch(&batch_input).unwrap();
    assert_eq!(batch_reports.len(), 5);

    for (i, batch_report) in batch_reports.iter().enumerate() {
        let mut individual_req = request.clone();
        individual_req.seed = 100 + i as u64;
        let individual_report =
            dispatch_simulate_game(&serde_json::to_vec(&individual_req).unwrap()).unwrap();
        assert_eq!(
            serde_json::to_value(batch_report).unwrap(),
            serde_json::to_value(individual_report).unwrap()
        );
    }
}
