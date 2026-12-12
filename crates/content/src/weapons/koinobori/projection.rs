use crate::build::{
    StaticHpContribution, StaticHpRequest, finish_weapon_projection, ratio, receipt,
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
    let item = crate::build::equipped_item(tables, actor, "fork_koinobori", "A Time Will Come")?;
    crate::build::require_nonexclusive(item, "A Time Will Come")?;

    let native = compile_native(tables, schema_version, content_id, actor)?;
    let parameters = crate::build::WeaponParameters::read(&native, "A Time Will Come")?;
    let parameter = |name: &str| ratio(parameters.exact_name(name)?);

    let proc = GearProcConfig::KoinoboriStats {
        atk_bonus: parameter("buff_koinobori_AtkUp")?,
        def_bonus: parameter("buff_koinobori_DefUp")?,
        hp_bonus: parameter("buff_koinobori_HpMaxUp")?,
    };

    let description =
        crate::build::upgrade_description(tables, item, actor.weapon_tier, "A Time Will Come")?;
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
    compile_native_weapon(
        tables,
        schema_version,
        content_id,
        &actor.weapon_id,
        actor.weapon_tier,
    )
}

fn compile_native_weapon(
    tables: &BTreeMap<String, Value>,
    schema_version: u32,
    content_id: &str,
    weapon_id: &str,
    refinement: u32,
) -> Result<Value, String> {
    let native = ntesim_data::weapon_passive_values::compile(
        tables,
        &ntesim_data::weapon_passive_values::Request {
            schema_version,
            content_id: content_id.into(),
            weapon_id: weapon_id.into(),
            refinement,
        },
    )?;
    let parameters = crate::build::WeaponParameters::read(&native, "A Time Will Come")?;
    let expected = [
        ("buff_koinobori_AtkUp", true),
        ("buff_koinobori_DefUp", true),
        ("buff_koinobori_HpMaxUp", true),
    ];
    parameters.check_members(&expected)?;
    Ok(native)
}

pub(crate) fn static_hp(
    request: &StaticHpRequest<'_>,
) -> Result<Option<StaticHpContribution>, String> {
    let Some(party) = request.party else {
        return Ok(None);
    };
    let distinct_elements = party
        .iter()
        .map(|actor| {
            Ok(ntesim_data::character::definition(&actor.character_id)?
                .element
                .key())
        })
        .collect::<Result<std::collections::BTreeSet<_>, String>>()?;
    if distinct_elements.len() < 3 {
        return Ok(None);
    }
    let native_report = compile_native_weapon(
        request.tables,
        request.schema_version,
        request.content_id,
        request.weapon_id,
        request.refinement,
    )?;
    let parameter = native_report["parameters"]
        .as_array()
        .ok_or("A Time Will Come parameters missing")?
        .iter()
        .find(|p| p["name_id"].as_str() == Some("buff_koinobori_HpMaxUp"))
        .ok_or("buff_koinobori_HpMaxUp parameter missing")?
        .clone();
    Ok(Some(StaticHpContribution {
        bonus: receipt(&parameter["selected"]["value"])?,
        parameter,
        native_report,
        settlement: "native derived HP plus base HP times the koinobori HP ratio when team has at least 3 distinct elements, rounded once to nearest integer, ties upward",
        with_awakening_settlement: "native build HP plus base HP times Koinobori team HP ratio and Edgar A5 HP ratio, rounded once to nearest integer, ties upward",
        studio: None,
    }))
}
