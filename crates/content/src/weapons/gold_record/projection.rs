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
        crate::build::equipped_item(tables, actor, "fork_GoldRecord", "Voice of the Voyager")?;

    let native = compile_native(tables, schema_version, content_id, actor)?;
    let parameters = crate::build::WeaponParameters::read(&native, "Voice of the Voyager")?;
    let parameter = |name: &str| parameters.exact_name(name);

    let duration_us = weapon_seconds_to_us(
        parameter("buff_GoldRecord_CD")?,
        "Voice of the Voyager duration",
    )?;

    let proc = GearProcConfig::GoldRecord {
        atk_bonus: ratio(parameter("buff_GoldRecord_AtkUp")?)?,
        qte_crit_damage_bonus: ratio(parameter("buff_GoldRecord_QteCritDmaUp")?)?,
        ult_crit_damage_per_stack: ratio(parameter("buff_GoldRecord_QCritDmaUp")?)?,
        duration_us,
    };

    let description =
        crate::build::upgrade_description(tables, item, actor.weapon_tier, "Voice of the Voyager")?;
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
    let parameters = crate::build::WeaponParameters::read(&native, "Voice of the Voyager")?;
    let expected = [
        ("buff_GoldRecord_AtkUp", true),
        ("buff_GoldRecord_QteCritDmaUp", true),
        ("buff_GoldRecord_QCritDmaUp", true),
        ("buff_GoldRecord_CD", false),
    ];
    parameters.check_members(&expected)?;
    Ok(native)
}
