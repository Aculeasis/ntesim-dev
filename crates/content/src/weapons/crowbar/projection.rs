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
    let item = crate::build::equipped_item(tables, actor, "fork_Crowbar", "Time Bandit")?;

    let native = compile_weapon_values(tables, schema_version, content_id, actor)?;
    let parameters = crate::build::WeaponParameters::read(&native, "Time Bandit")?;
    let expected = [("buff_Crowbar_Unbal", false), ("buff_Crowbar_CD", false)];
    parameters.check_members(&expected)?;
    let parameter = |name: &str| parameters.fraction(name);
    let proc = GearProcConfig::CrowbarBreak {
        break_intensity_bonus: ratio(parameter("buff_Crowbar_Unbal")?)?,
        duration_us: weapon_seconds_to_us(parameter("buff_Crowbar_CD")?, "Time Bandit duration")?,
    };
    let description =
        crate::build::upgrade_description(tables, item, actor.weapon_tier, "Time Bandit")?;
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
