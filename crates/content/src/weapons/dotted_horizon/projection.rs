use crate::build::{
    compile_weapon_values, finish_weapon_projection, ratio, receipt, weapon_seconds_to_us,
    weapon_wearer_item,
};
use crate::simulation::{GameActorConfig, GearProcConfig};
use ntesim_data::weapon_refinements::DOTTED_HORIZON_PARAMETERS;
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub(crate) fn project(
    tables: &BTreeMap<String, Value>,
    schema_version: u32,
    content_id: &str,
    actor: &mut GameActorConfig,
    positions: &[usize],
) -> Result<Value, String> {
    weapon_wearer_item(tables, &actor.character_id, "fork_exe", "Dotted Horizon")?;
    let values = compile_weapon_values(tables, schema_version, content_id, actor)?;
    let parameters = crate::build::WeaponParameters::read(&values, "Dotted Horizon")?
        .ordered(&DOTTED_HORIZON_PARAMETERS)?;
    let selected = |index: usize| receipt(&parameters[index]["selected"]["value"]);
    let proc = GearProcConfig::DottedHorizon {
        crit_damage_bonus: ratio(selected(0)?)?,
        atk_bonus: ratio(selected(1)?)?,
        summon_damage_per_stack: ratio(selected(2)?)?,
        duration_us: weapon_seconds_to_us(selected(3)?, "Dotted Horizon duration")?,
    };
    finish_weapon_projection(
        actor,
        positions,
        proc,
        values,
        json!({
            "runtime_execution_validated": true,
        }),
    )
}
