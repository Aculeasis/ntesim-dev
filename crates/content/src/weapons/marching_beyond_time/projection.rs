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
    let item = crate::build::equipped_item(tables, actor, "fork_Time", "Marching Beyond Time")?;

    let native = compile_native(tables, schema_version, content_id, actor)?;
    let parameters = crate::build::WeaponParameters::read(&native, "Marching Beyond Time")?;
    let parameter = |name: &str| {
        let selected = parameters
            .selected(name)
            .map_err(|_| format!("Marching Beyond Time parameter {name} missing"))?;
        receipt(selected)
    };
    let duration_us = weapon_seconds_to_us(
        parameter("buff_Time_DefIgnore_Dur")?,
        "Marching Beyond Time duration",
    )?;
    let proc = GearProcConfig::MarchingBeyondTime {
        atk_bonus: ratio(parameter("buff_Time_AtkUp")?)?,
        state_crit_damage_bonus: ratio(parameter("buff_Time_stateCritDamageUp")?)?,
        crit_damage_per_stack: ratio(parameter("buff_Time_CritDamageUp")?)?,
        def_ignore: ratio(parameter("buff_Time_DefIgnore")?)?,
        def_ignore_duration_us: duration_us,
    };
    let upgrade =
        crate::build::upgrade_description(tables, item, actor.weapon_tier, "Marching Beyond Time")?;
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
    let parameters = crate::build::WeaponParameters::read(&native, "Marching Beyond Time")?;
    let expected = [
        ("buff_Time_AtkUp", true),
        ("buff_Time_stateCritDamageUp", true),
        ("buff_Time_CritDamageUp", true),
        ("buff_Time_DefIgnore", true),
        ("buff_Time_DefIgnore_Dur", false),
    ];
    parameters.check_members(&expected)?;
    Ok(native)
}
