use crate::build::{compile_weapon_values, finish_weapon_projection, ratio, weapon_seconds_to_us};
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
    let item = crate::build::equipped_item(
        tables,
        actor,
        "fork_spider",
        "Failing You, Heavy in My Heart",
    )?;

    let native = compile_native(tables, schema_version, content_id, actor)?;
    let parameters =
        crate::build::WeaponParameters::read(&native, "Failing You, Heavy in My Heart")?;
    let parameter = |name: &str| parameters.exact_name(name);

    let duration_us = weapon_seconds_to_us(
        parameter("buff_spider_CD")?,
        "Failing You, Heavy in My Heart duration",
    )?;

    let proc = GearProcConfig::SpiderTeamAtk {
        atk_bonus_per_stack: ratio(parameter("buff_spider_AtkUp")?)?,
        atk_bonus_max_stack: ratio(parameter("buff_spider_AtkUp2")?)?,
        duration_us,
    };

    let description = crate::build::upgrade_description(
        tables,
        item,
        actor.weapon_tier,
        "Failing You, Heavy in My Heart",
    )?;
    finish_weapon_projection(
        actor,
        positions,
        proc,
        native,
        json!({
            "runtime_execution_validated": true,
            "native_description": crate::build::native_description(&description["Description"]),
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
    let parameters =
        crate::build::WeaponParameters::read(&native, "Failing You, Heavy in My Heart")?;
    let expected = [
        ("buff_spider_CD", false),
        ("buff_spider_AtkUp", true),
        ("buff_spider_AtkUp2", true),
    ];
    parameters.check_members(&expected)?;
    Ok(native)
}
