use crate::report_context::constant_report;
use ntesim_contracts::sha256;
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path};

pub(crate) fn composition_enumeration_report(csv_path: Option<&Path>) -> Result<Value, String> {
    let coverage = ntesim_data::character::released_inventory();
    let csv_content = crate::report_context::variants(csv_path)?;
    let report = ntesim_research::composition::enumerate_compositions(&coverage, &csv_content)?;
    let mut value = serde_json::to_value(&report).map_err(|e| e.to_string())?;

    value["input_hashes"] = json!({"variants.csv":sha256(csv_content.as_bytes())});

    Ok(value)
}

pub(crate) fn published_acceptance_report(out_dir: Option<&Path>) -> Result<Value, String> {
    let coverage = ntesim_data::character::released_inventory();
    let conditions_bytes = ntesim_data::research_inputs::CONDITIONS_JSON.as_bytes();
    let conditions: Value = serde_json::from_slice(conditions_bytes).map_err(|e| e.to_string())?;
    let variants_csv = ntesim_data::research_inputs::VARIANTS_CSV;
    let (deliverables, all_comp_csv, published_csv, arch_csv, manifest_json) =
        ntesim_research::acceptance_spec::compile_acceptance_deliverables(
            &coverage,
            &conditions,
            variants_csv,
        )?;

    if let Some(dir) = out_dir {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        fs::write(dir.join("all_compositions.csv"), all_comp_csv.as_bytes())
            .map_err(|e| format!("{}: {e}", dir.join("all_compositions.csv").display()))?;
        fs::write(dir.join("published_variants.csv"), published_csv.as_bytes())
            .map_err(|e| format!("{}: {e}", dir.join("published_variants.csv").display()))?;
        fs::write(dir.join("archetypes.csv"), arch_csv.as_bytes())
            .map_err(|e| format!("{}: {e}", dir.join("archetypes.csv").display()))?;
        fs::write(dir.join("run_manifest.json"), manifest_json.as_bytes())
            .map_err(|e| format!("{}: {e}", dir.join("run_manifest.json").display()))?;
    }

    let mut report_value = serde_json::to_value(&deliverables).map_err(|e| e.to_string())?;
    let mut input_hashes = BTreeMap::new();
    input_hashes.insert("conditions.json".to_string(), sha256(conditions_bytes));
    input_hashes.insert(
        "published_variants.csv".to_string(),
        sha256(variants_csv.as_bytes()),
    );
    report_value["input_hashes"] = json!(input_hashes);

    Ok(report_value)
}

pub(crate) fn published_finalist_report(
    input: &[u8],
    variants_csv_path: Option<&Path>,
) -> Result<Value, String> {
    if input.len() > 1024 * 1024 {
        return Err("finalist evaluation request exceeds 1 MiB".into());
    }
    let request: ntesim_research::finalists::FinalistValidationRequest =
        serde_json::from_slice(input).map_err(|e| e.to_string())?;

    let variants_csv = crate::report_context::variants(variants_csv_path)?;

    constant_report(input, &ntesim_data::team::TABLES, |_tables, coverage| {
        let limits = ntesim_core::execution::ExecutionLimits::default();
        let report = ntesim_research::finalists::evaluate_finalist(
            coverage,
            &variants_csv,
            &request,
            &limits,
        )?;
        serde_json::to_value(&report).map_err(|e| e.to_string())
    })
}

pub(crate) fn verify_tabular_report(fixture_path: Option<&Path>) -> Result<Value, String> {
    let (fixture_bytes, custom_cases) = match fixture_path {
        Some(p) => {
            let bytes = fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?;
            if bytes.len() > 1024 * 1024 {
                return Err("tabular fixture exceeds 1 MiB".into());
            }
            let cases: Vec<ntesim_research::tabular_verification::TabularTestCase> =
                serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
            (bytes, Some(cases))
        }
        None => (b"default-tabular-battery".to_vec(), None),
    };

    constant_report(
        &fixture_bytes,
        &ntesim_data::team::TABLES,
        |_tables, _coverage| {
            let report = ntesim_research::tabular_verification::run_tabular_verification(
                custom_cases.as_deref(),
            )?;
            serde_json::to_value(&report).map_err(|e| e.to_string())
        },
    )
}

fn read_json<T: serde::de::DeserializeOwned>(
    path: &Path,
    mib: usize,
    label: &str,
) -> Result<(Vec<u8>, T), String> {
    let bytes = fs::read(path).map_err(|error| format!("{}: {error}", path.display()))?;
    if bytes.len() > mib * 1024 * 1024 {
        return Err(format!("{label} exceeds {mib} MiB"));
    }
    let input = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    Ok((bytes, input))
}

fn request_input<
    C: serde::de::DeserializeOwned,
    T: serde::Serialize + serde::de::DeserializeOwned,
>(
    path: Option<&Path>,
    label: &str,
    default: fn() -> T,
    checkpoint: Option<&Path>,
    checkpoint_mib: usize,
    install: impl FnOnce(&mut T, C),
) -> Result<(Vec<u8>, T), String> {
    // Hash the authored bytes, even if a separate checkpoint is supplied.
    let (bytes, mut request) = if let Some(path) = path {
        read_json(path, 1, label)?
    } else {
        let request = default();
        (
            serde_json::to_vec(&request).map_err(|error| error.to_string())?,
            request,
        )
    };
    if let Some(path) = checkpoint {
        install(
            &mut request,
            read_json(path, checkpoint_mib, "checkpoint file")?.1,
        );
    }
    Ok((bytes, request))
}

pub(crate) fn pilot_report(
    request_path: Option<&Path>,
    checkpoint_path: Option<&Path>,
) -> Result<Value, String> {
    let (request_bytes, request) = request_input(
        request_path,
        "pilot request",
        ntesim_research::pilot::default_pilot_request,
        checkpoint_path,
        16,
        |request, checkpoint| request.resume_checkpoint = Some(checkpoint),
    )?;

    constant_report(
        &request_bytes,
        &ntesim_data::team::TABLES,
        |_tables, coverage| {
            let limits = ntesim_core::execution::ExecutionLimits::default();
            let report = ntesim_research::pilot::run_pilot(coverage, &request, &limits)?;
            serde_json::to_value(&report).map_err(|e| e.to_string())
        },
    )
}

pub(crate) fn acceptance_run_report(
    request_path: Option<&Path>,
    checkpoint_path: Option<&Path>,
    variants_csv_path: Option<&Path>,
    conditions_path: Option<&Path>,
) -> Result<Value, String> {
    let (request_bytes, request) = request_input(
        request_path,
        "acceptance run request",
        ntesim_research::acceptance_runner::default_acceptance_request,
        checkpoint_path,
        32,
        |request, checkpoint| request.resume_checkpoint = Some(checkpoint),
    )?;

    let variants_csv = crate::report_context::variants(variants_csv_path)?;

    let conditions: Value =
        serde_json::from_str(&crate::report_context::conditions(conditions_path)?)
            .map_err(|e| e.to_string())?;

    constant_report(
        &request_bytes,
        &ntesim_data::team::TABLES,
        |_tables, coverage| {
            let limits = ntesim_core::execution::ExecutionLimits::default();
            let report = ntesim_research::acceptance_runner::run_acceptance_pipeline(
                coverage,
                &conditions,
                &variants_csv,
                &request,
                &limits,
            )?;
            serde_json::to_value(&report).map_err(|e| e.to_string())
        },
    )
}
