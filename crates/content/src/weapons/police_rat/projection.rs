use crate::build::{
    WeaponParameters, compile_weapon_values, finish_weapon_projection, ratio, weapon_wearer_item,
};
use crate::simulation::{GameActorConfig, GearProcConfig};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub(super) const PARAMETERS: &[(&str, bool)] = &[
    ("buff_PoliceRat_AtkUp", true),
    ("buff_PoliceRat_Up", true),
    ("buff_PoliceRat_SkillDamage", true),
    ("buff_Rat_CD", false),
];

pub(crate) fn project(
    tables: &BTreeMap<String, Value>,
    schema_version: u32,
    content_id: &str,
    actor: &mut GameActorConfig,
    positions: &[usize],
) -> Result<Value, String> {
    let item = weapon_wearer_item(
        tables,
        &actor.character_id,
        "fork_PoliceRat",
        "Justice Executioner",
    )?;
    crate::build::require_nonexclusive(item, "Justice Executioner")?;

    let native = compile_weapon_values(tables, schema_version, content_id, actor)?;
    let parameters = WeaponParameters::new(&native, PARAMETERS, "Justice Executioner")?;
    let parameter = |name: &str| parameters.fraction(name);
    let proc = GearProcConfig::PoliceRatBoss {
        atk_bonus: ratio(parameter("buff_PoliceRat_AtkUp")?)?,
        boss_damage_bonus: ratio(parameter("buff_PoliceRat_Up")?)?,
    };
    let description = crate::build::native_description(&native["description"]);
    finish_weapon_projection(
        actor,
        positions,
        proc,
        native,
        json!({
            "runtime_execution_validated": true,
            "native_description": description,
            "summon_arc_scope": "buff_PoliceRat_SkillDamage and buff_Rat_CD drive the Arc: Officer Whisker summon; executed via Arc admission and periodic ticks"
        }),
    )
}
