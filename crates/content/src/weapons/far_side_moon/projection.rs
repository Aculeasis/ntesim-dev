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
    crate::build::equipped_item(tables, actor, "fork_prism", "Far Side of the Moon")?;
    let native = compile_weapon_values(tables, schema_version, content_id, actor)?;
    let parameters = crate::build::WeaponParameters::read(&native, "Far Side of the Moon")?;
    let expected = [
        ("buff_Prism_CritUp", true),
        ("buff_Prism_DamageUp1", true),
        ("buff_Prism_DamageUp2", true),
        ("buff_Prism_LakshanaUp", true),
        ("buff_Prism_DamageUp2_CD", false),
    ];
    parameters.check_members(&expected)?;
    let parameter = |name: &str| parameters.fraction(name);
    let duration_us = weapon_seconds_to_us(
        parameter("buff_Prism_DamageUp2_CD")?,
        "Far Side of the Moon duration",
    )?;
    let proc = GearProcConfig::FarSideMoon {
        crit_rate_bonus: ratio(parameter("buff_Prism_CritUp")?)?,
        skill_damage_bonus: ratio(parameter("buff_Prism_DamageUp1")?)?,
        basic_attack_damage_bonus: ratio(parameter("buff_Prism_DamageUp2")?)?,
        lakshana_damage_bonus: ratio(parameter("buff_Prism_LakshanaUp")?)?,
        duration_us,
    };
    finish_weapon_projection(
        actor,
        positions,
        proc,
        native,
        json!({"runtime_execution_validated":true,
        "runtime_evidence":"The wearer receives the full Skill bonus from the first hit. Redirect admission refreshes the Basic Attack and Lakshana bonuses for 15 World seconds.",
        "known_gaps":"Damage categories approximate native damage tags when packet tags are unavailable."}),
    )
}
