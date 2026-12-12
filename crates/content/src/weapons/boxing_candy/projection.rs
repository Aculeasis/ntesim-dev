use crate::build::{compile_weapon_values, finish_weapon_projection, ratio, receipt};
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
    let parameters = crate::build::WeaponParameters::read(&native, "Boxing Candy")?;
    let expected = [
        ("buff_BoxingCandy_Up", true),
        ("buff_BoxingCandy_Up2", true),
    ];
    let parameters = parameters.ordered(&expected)?;
    let proc = GearProcConfig::BoxingCandyDamage {
        damage_bonus: ratio(receipt(&parameters[0]["selected"]["value"])?)?,
        low_hp_damage_bonus: ratio(receipt(&parameters[1]["selected"]["value"])?)?,
    };
    finish_weapon_projection(
        actor,
        positions,
        proc,
        native,
        json!({"runtime_execution_validated":true}),
    )
}
