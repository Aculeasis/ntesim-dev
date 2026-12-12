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
    let parameters = crate::build::WeaponParameters::read(&native, "Ravenous Blade")?;
    let expected = [
        ("buff_DemonBlade_Crit", true),
        ("buff_DemonBlade_CritDamageUp", true),
        ("buff_DemonBlade_CD", false),
    ];
    let parameters = parameters.ordered(&expected)?;
    let duration_us = weapon_seconds_to_us(
        receipt(&parameters[2]["selected"]["value"])?,
        "Ravenous Blade duration",
    )?;
    let proc = GearProcConfig::DemonBlade {
        crit_rate_bonus: ratio(receipt(&parameters[0]["selected"]["value"])?)?,
        crit_damage_per_stack: ratio(receipt(&parameters[1]["selected"]["value"])?)?,
        duration_us,
        icd_us: 300_000,
    };
    finish_weapon_projection(
        actor,
        positions,
        proc,
        native,
        json!({"runtime_execution_validated":false}),
    )
}
