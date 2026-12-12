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
    let item = crate::build::equipped_item(tables, actor, "fork_oulaquantao", "Oraora!")?;
    crate::build::require_nonexclusive(item, "Oraora!")?;

    let native = compile_weapon_values(tables, schema_version, content_id, actor)?;
    let parameters = crate::build::WeaponParameters::read(&native, "Oraora!")?;
    let expected = [("buff_wujinjieti_CD", false), ("buff_wujinjieti_Up", true)];
    parameters.check_members(&expected)?;
    let parameter = |name: &str| parameters.fraction(name);
    let duration_us = weapon_seconds_to_us(parameter("buff_wujinjieti_CD")?, "Oraora! duration")?;
    let proc = GearProcConfig::OraoraBasicAttackDamage {
        damage_bonus_per_stack: ratio(parameter("buff_wujinjieti_Up")?)?,
        duration_us,
    };
    let description =
        crate::build::upgrade_description(tables, item, actor.weapon_tier, "Oraora!")?;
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
