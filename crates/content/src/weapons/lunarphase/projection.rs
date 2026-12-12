use crate::build::{
    compile_weapon_values, finish_weapon_projection, ratio, receipt, weapon_seconds_to_us,
};
use crate::simulation::{GameActorConfig, GearProcConfig};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub(crate) fn project(
    tables: &BTreeMap<String, Value>,
    schema_version: u32,
    content_id: &str,
    actor: &mut GameActorConfig,
    positions: &[usize],
) -> Result<Value, String> {
    let native = compile_weapon_values(tables, schema_version, content_id, actor)?;
    let parameters = crate::build::WeaponParameters::read(&native, "Blushing Mirage")?;
    let expected = [
        ("buff_LunarPhase_Atk", true),
        ("buff_LunarPhase_Up", true),
        ("buff_LunarPhase_DefIgnore", true),
        ("buff_LunarPhase_CD", false),
    ];
    let parameters = parameters.ordered(&expected)?;
    let duration_us = weapon_seconds_to_us(
        receipt(&parameters[3]["selected"]["value"])?,
        "Blushing Mirage duration",
    )?;
    let proc = GearProcConfig::LunarPhase {
        atk_bonus: ratio(receipt(&parameters[0]["selected"]["value"])?)?,
        cosmos_bonus: ratio(receipt(&parameters[1]["selected"]["value"])?)?,
        def_ignore: ratio(receipt(&parameters[2]["selected"]["value"])?)?,
        duration_us,
    };
    finish_weapon_projection(
        actor,
        positions,
        proc,
        native,
        json!({"runtime_execution_validated":true,
        "runtime_evidence":"T1-T5 legal Shinku scripts fund two initial Bursts from zero, check native packet damage with independent base-ATK/Cosmos/DEF arithmetic and preserve off-field window expiry, aggregation and replay through native/WASM/Worker consumers.",
        "known_gaps":"The Shinku scenario exercises initial Bursts. Native callback order, clock behavior, listener cleanup and Rage follow-up event dispatch remain unverified."}),
    )
}
