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
    let item = crate::build::equipped_item(tables, actor, "fork_BitGame", "Blow up the Crowd")?;

    let native = compile_native(tables, schema_version, content_id, actor)?;
    let parameters = crate::build::WeaponParameters::read(&native, "Blow up the Crowd")?;
    let parameter = |name: &str| parameters.exact_name(name);

    let off_field_icd_us =
        weapon_seconds_to_us(parameter("buff_BitGame2_CD")?, "Blow up the Crowd duration")?;

    let proc = GearProcConfig::BitGame {
        off_field_atk_base: ratio(parameter("buff_BitGame2_AtkUp1")?)?,
        off_field_atk_per_stack: ratio(parameter("buff_BitGame2_AtkUp2")?)?,
        off_field_icd_us,
        on_field_psyche_base: ratio(parameter("buff_BitGame2_DamageUpPsycheBase1")?)?,
        on_field_psyche_per_stack: ratio(parameter("buff_BitGame2_DamageUpPsycheBase2")?)?,
    };

    let description =
        crate::build::upgrade_description(tables, item, actor.weapon_tier, "Blow up the Crowd")?;
    finish_weapon_projection(
        actor,
        positions,
        proc,
        native,
        json!({
            "runtime_execution_validated": true,
            "native_description": crate::build::native_description(&description["Description"]),
        }),
    )
}

pub(crate) fn compile_native(
    tables: &BTreeMap<String, Value>,
    schema_version: u32,
    content_id: &str,
    actor: &GameActorConfig,
) -> Result<Value, String> {
    let native = compile_weapon_values(tables, schema_version, content_id, actor)?;
    let parameters = crate::build::WeaponParameters::read(&native, "Blow up the Crowd")?;
    let expected = [
        ("buff_BitGame2_AtkUp1", true),
        ("buff_BitGame2_AtkUp2", true),
        ("buff_BitGame2_CD", false),
        ("buff_BitGame2_DamageUpPsycheBase1", true),
        ("buff_BitGame2_DamageUpPsycheBase2", true),
    ];
    parameters.check_members(&expected)?;
    Ok(native)
}
