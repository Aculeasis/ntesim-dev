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
    let parameters = crate::build::WeaponParameters::read(&native, "Motor Candy")?;
    let parameters = parameters.ordered(&[
        ("buff_MotorCandy_CD", false),
        ("buff_MotorCandy_AtkUp", true),
    ])?;
    let duration_us = weapon_seconds_to_us(
        receipt(&parameters[0]["selected"]["value"])?,
        "Motor Candy duration",
    )?;
    let proc = GearProcConfig::MotorCandyAtk {
        atk_per_stack: ratio(receipt(&parameters[1]["selected"]["value"])?)?,
        interval_us: duration_us,
    };
    finish_weapon_projection(
        actor,
        positions,
        proc,
        native,
        json!({"runtime_execution_validated":true}),
    )
}
