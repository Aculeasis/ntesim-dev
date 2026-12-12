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
    let item = crate::build::equipped_item(tables, actor, "fork_vine", "Be Happy")?;
    let native = compile_native(tables, schema_version, content_id, actor)?;
    let parameters = crate::build::WeaponParameters::read(&native, "Be Happy")?;
    let parameter = |name: &str| {
        let selected = parameters
            .selected(name)
            .map_err(|_| format!("Be Happy parameter {name} missing"))?;
        receipt(selected)
    };
    let cooldown_us = weapon_seconds_to_us(parameter("buff_vine_CD")?, "Be Happy cooldown")?;
    let proc = GearProcConfig::BeHappy {
        heal_ratio: ratio(parameter("buff_vine_Hp")?)?,
        cooldown_us,
    };
    let upgrade = crate::build::upgrade_description(tables, item, actor.weapon_tier, "Be Happy")?;
    finish_weapon_projection(
        actor,
        positions,
        proc,
        native,
        json!({
            "runtime_execution_validated": true,
            "native_description": crate::build::native_description(&upgrade["Description"]),
        }),
    )
}

pub(crate) fn compile_native(
    tables: &BTreeMap<String, Value>,
    schema_version: u32,
    content_id: &str,
    actor: &GameActorConfig,
) -> Result<Value, String> {
    let native = compile_weapon_values(tables, schema_version, content_id, actor)?;
    let parameters = crate::build::WeaponParameters::read(&native, "Be Happy")?;
    let expected = [("buff_vine_Hp", true), ("buff_vine_CD", false)];
    parameters.check_members(&expected)?;
    Ok(native)
}
