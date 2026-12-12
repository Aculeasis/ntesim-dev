use crate::build::{
    compile_weapon_values, finish_weapon_projection, ratio, receipt, weapon_seconds_to_us,
};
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
    let item = crate::build::equipped_item(tables, actor, "fork_wushoutieyu", "Raging Flames")?;
    let character = ntesim_data::character::definition(&actor.character_id)?;
    let exclusives = item["ElementData"]["ExclusiveCharacterIDArray"]
        .as_array()
        .ok_or("Raging Flames exclusive wearer list missing")?;
    if !exclusives.is_empty()
        && !exclusives
            .iter()
            .any(|id| id.as_str().is_some_and(|id| id == character.native_id))
    {
        return Err("Raging Flames is exclusive to a different wearer".into());
    }
    let native = compile_weapon_values(tables, schema_version, content_id, actor)?;
    let parameters = crate::build::WeaponParameters::read(&native, "Raging Flames")?;
    let expected = [
        ("buff_wushoutieyu_Up", true),
        ("buff_wushoutieyu_CD", false),
        ("buff_wushoutieyu_Up2", true),
        ("buff_wushoutieyu_UpLakshana", true),
    ];
    parameters.check_members(&expected)?;
    let parameter = |name: &str| parameters.selected(name);
    let duration_us = weapon_seconds_to_us(
        receipt(parameter("buff_wushoutieyu_CD")?)?,
        "Raging Flames duration",
    )?;
    let proc = GearProcConfig::RagingFlames {
        redirect_ultimate_bonus: ratio(receipt(parameter("buff_wushoutieyu_Up")?)?)?,
        duration_us,
        redirect_skill_stack_bonus: ratio(receipt(parameter("buff_wushoutieyu_Up2")?)?)?,
        lakshana_bonus: ratio(receipt(parameter("buff_wushoutieyu_UpLakshana")?)?)?,
    };
    finish_weapon_projection(
        actor,
        positions,
        proc,
        native,
        json!({"runtime_execution_validated":true,
        "runtime_evidence":"T1 and T5 source-based Hathor runs compare native packets against a passive-free control across two paid Bursts, two Skill stacks per window, switches and expiry. Runtime checks cover overlapping Ultimates, exact expiry, delayed delivery and Linko's charged Branch.",
        "known_gaps":"The native stack effect triggers on successful Skill finish. The simulator uses successful Skill admission until wearer finish events are bound. Native callback ordering and Linko A4 field pulse tag overlap remain unverified."}),
    )
}
