use crate::build::{compile_weapon_values, finish_weapon_projection, ratio, weapon_seconds_to_us};
use crate::simulation::{GameActorConfig, GearProcConfig};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub(crate) fn project(
    tables: &BTreeMap<String, Value>,
    schema_version: u32,
    content_id: &str,
    relative_duration_us: u64,
    actor: &mut GameActorConfig,
    positions: &[usize],
) -> Result<Value, String> {
    let native = compile_weapon_values(tables, schema_version, content_id, actor)?;
    let parameters = native["parameters"]
        .as_array()
        .ok_or("Blast Candy parameters missing")?;
    if parameters.len() != 2 {
        return Err("unsupported additional Blast Candy parameter dependencies".into());
    }
    let parameters = crate::build::WeaponParameters::read(&native, "Blast Candy")?;
    let parameter = |name: &str, percent: bool| parameters.with_unit(name, percent);
    let duration_us = weapon_seconds_to_us(
        parameter("buff_BlastCandy_CD", false)?,
        "Blast Candy duration",
    )?;
    relative_duration_us
        .checked_add(duration_us)
        .ok_or("Blast Candy projected deadline overflow")?;
    let proc = GearProcConfig::BlastCandyAtk {
        atk_bonus: ratio(parameter("buff_BlastCandy_AtkUp", true)?)?,
        duration_us,
    };
    finish_weapon_projection(
        actor,
        positions,
        proc,
        native,
        json!({"runtime_execution_validated":true}),
    )
}
