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
    let item = crate::build::equipped_item(tables, actor, "fork_Butterfly", "Reality Refuge")?;
    crate::build::require_nonexclusive(item, "Reality Refuge")?;

    let native = compile_weapon_values(tables, schema_version, content_id, actor)?;
    let parameters = crate::build::WeaponParameters::read(&native, "Reality Refuge")?;
    let expected = [
        ("buff_Butterfly_DamageUpNatureBase", true),
        ("buff_Butterfly_attachedup", true),
        ("buff_Butterfly_attachedup2", true),
        ("buff_Butterfly_CD", false),
    ];
    parameters.check_members(&expected)?;
    let parameter = |name: &str| parameters.fraction(name);
    let duration_us =
        weapon_seconds_to_us(parameter("buff_Butterfly_CD")?, "Reality Refuge duration")?;

    let proc = GearProcConfig::ButterflyDamage {
        anima_bonus: ratio(parameter("buff_Butterfly_DamageUpNatureBase")?)?,
        attachment_bonus: ratio(parameter("buff_Butterfly_attachedup")?)?,
        ult_attachment_bonus: ratio(parameter("buff_Butterfly_attachedup2")?)?,
        ult_duration_us: duration_us,
    };
    finish_weapon_projection(
        actor,
        positions,
        proc,
        native,
        json!({"runtime_execution_validated":true}),
    )
}
