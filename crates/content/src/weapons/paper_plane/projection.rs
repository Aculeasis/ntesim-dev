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
    let parameters = crate::build::WeaponParameters::read(&native, "Paper Plane")?;
    let parameters = parameters.ordered(&[("buff_PaperPlane_Up", true)])?;
    let proc = GearProcConfig::PaperPlaneDamage {
        damage_bonus: ratio(receipt(&parameters[0]["selected"]["value"])?)?,
    };
    finish_weapon_projection(
        actor,
        positions,
        proc,
        native,
        json!({"runtime_execution_validated":false}),
    )
}
