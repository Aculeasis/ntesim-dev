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
    let parameters = crate::build::WeaponParameters::read(&native, "Stellar Veil")?;
    let expected = [
        ("buff_moon_PsycheUp", true),
        ("buff_moon_CritDamageUp", true),
        ("buff_moon_CD", false),
    ];
    let parameters = parameters.ordered(&expected)?;
    let duration_us = weapon_seconds_to_us(
        receipt(&parameters[2]["selected"]["value"])?,
        "Stellar Veil duration",
    )?;
    let proc = GearProcConfig::Moon {
        psyche_bonus: ratio(receipt(&parameters[0]["selected"]["value"])?)?,
        crit_damage_per_stack: ratio(receipt(&parameters[1]["selected"]["value"])?)?,
        duration_us,
        icd_us: 100_000,
    };
    finish_weapon_projection(
        actor,
        positions,
        proc,
        native,
        json!({"runtime_execution_validated":false}),
    )
}
