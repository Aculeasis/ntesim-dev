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
    let parameters = crate::build::WeaponParameters::read(&native, "Noros")?;
    let expected = [
        ("buff_nonos_AtkUp", true),
        ("buff_nonos_CD", false),
        ("buff_nonos_CD2", false),
    ];
    let parameters = parameters.ordered(&expected)?;
    let micros = |index: usize| -> Result<u64, String> {
        crate::build::integral_micros(
            receipt(&parameters[index]["selected"]["value"])?,
            "Noros requires positive integral microseconds",
            "Noros duration exceeds u64",
        )
    };
    let proc = GearProcConfig::NorosAtk {
        atk_bonus: ratio(receipt(&parameters[0]["selected"]["value"])?)?,
        duration_us: micros(1)?,
        cooldown_us: micros(2)?,
    };
    finish_weapon_projection(
        actor,
        positions,
        proc,
        native,
        json!({"runtime_execution_validated":false}),
    )
}
