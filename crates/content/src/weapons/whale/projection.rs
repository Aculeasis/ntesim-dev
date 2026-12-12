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
    let item = crate::build::equipped_item(tables, actor, "fork_Whale", "Song of the Whale")?;
    crate::build::require_nonexclusive(item, "Song of the Whale")?;

    let native = compile_weapon_values(tables, schema_version, content_id, actor)?;
    let parameters = crate::build::WeaponParameters::read(&native, "Song of the Whale")?;
    let expected = [
        ("buff_Whale_AtkUp", true),
        ("buff_Whale_Up", true),
        ("buff_Whale_Hp", true),
        ("buff_Whale_CD", false),
    ];
    parameters.check_members(&expected)?;
    let parameter = |name: &str| parameters.fraction(name);
    let proc = GearProcConfig::WhaleAtk {
        atk_bonus: ratio(parameter("buff_Whale_AtkUp")?)?,
        broken_damage_bonus: ratio(parameter("buff_Whale_Up")?)?,
        kill_heal: ratio(parameter("buff_Whale_Hp")?)?,
        kill_heal_cooldown_us: weapon_seconds_to_us(
            parameter("buff_Whale_CD")?,
            "Song of the Whale kill-heal cooldown",
        )?,
    };
    let description =
        crate::build::upgrade_description(tables, item, actor.weapon_tier, "Song of the Whale")?;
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
