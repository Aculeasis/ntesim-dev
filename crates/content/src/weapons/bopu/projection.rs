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
    let item =
        crate::build::equipped_item(tables, actor, "fork_bopu", "Cosmos Daze, Wild Reverie")?;
    crate::build::require_nonexclusive(item, "Cosmos Daze, Wild Reverie")?;

    let native = compile_weapon_values(tables, schema_version, content_id, actor)?;
    let parameters = crate::build::WeaponParameters::read(&native, "Cosmos Daze, Wild Reverie")?;
    let expected = [
        ("buff_haokewu_CD", false),
        ("buff_haokewu_Up", true),
        ("buff_haokewu_CD2", false),
    ];
    parameters.check_members(&expected)?;
    let parameter = |name: &str| parameters.fraction(name);
    let duration_us = weapon_seconds_to_us(
        parameter("buff_haokewu_CD")?,
        "Cosmos Daze, Wild Reverie duration",
    )?;

    let cooldown_us = weapon_seconds_to_us(
        parameter("buff_haokewu_CD2")?,
        "Cosmos Daze, Wild Reverie cooldown",
    )?;

    let proc = GearProcConfig::BopuDamage {
        damage_bonus: ratio(parameter("buff_haokewu_Up")?)?,
        duration_us,
        cooldown_us,
    };
    let description = crate::build::upgrade_description(
        tables,
        item,
        actor.weapon_tier,
        "Cosmos Daze, Wild Reverie",
    )?;
    finish_weapon_projection(
        actor,
        positions,
        proc,
        native,
        json!({
            "runtime_execution_validated": true,
            "native_description": crate::build::native_description(&description["Description"])
        }),
    )
}
