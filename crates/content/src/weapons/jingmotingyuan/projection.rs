use crate::build::{
    WeaponParameters, compile_weapon_values, finish_weapon_projection, ratio, weapon_seconds_to_us,
    weapon_wearer_item,
};
use crate::simulation::{GameActorConfig, GearProcConfig};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub(super) const PARAMETERS: &[(&str, bool)] = &[
    ("buff_tingyuan_CD", false),
    ("buff_tingyuan_CritDamageUp", true),
    ("buff_tingyuan_HPreduce", true),
    ("buff_tingyuan_CD2", false),
    (super::arc::HARSH, true),
    (super::arc::NAGGING, true),
];

pub(crate) fn project(
    tables: &BTreeMap<String, Value>,
    schema_version: u32,
    content_id: &str,
    actor: &mut GameActorConfig,
    positions: &[usize],
) -> Result<Value, String> {
    weapon_wearer_item(
        tables,
        &actor.character_id,
        "fork_jingmotingyuan",
        "Silent Garden",
    )?;

    let native = compile_weapon_values(tables, schema_version, content_id, actor)?;
    let parameters = WeaponParameters::new(&native, PARAMETERS, "Silent Garden")?;
    let parameter = |name: &str| parameters.fraction(name);
    let proc = GearProcConfig::JingmotingyuanCrit {
        crit_damage_bonus: ratio(parameter("buff_tingyuan_CritDamageUp")?)?,
        duration_us: weapon_seconds_to_us(
            parameter("buff_tingyuan_CD")?,
            "Silent Garden duration",
        )?,
    };
    let description = crate::build::native_description(&native["description"]);
    finish_weapon_projection(
        actor,
        positions,
        proc,
        native,
        json!({
            "runtime_execution_validated": true,
            "native_description": description
        }),
    )
}
