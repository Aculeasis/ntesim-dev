use crate::build::{ratio, receipt, weapon_seconds_to_us};
use crate::simulation::{GameActorConfig, GearProcConfig};
use serde_json::Value;
use std::collections::BTreeMap;

pub(crate) fn compile(tables: &BTreeMap<String, Value>) -> Result<(GearProcConfig, Value), String> {
    let native = ntesim_data::set_passive_values::diabolos(tables)?;
    let parameters = &native["parameters"];
    let ignore = ratio(receipt(&parameters["Chaos2_4_IgnoreChaos"]["selected"])?)?;
    let powered = ratio(receipt(&parameters["Chaos2_4_IgnoreChaos2"]["selected"])?)?;
    let duration_us = weapon_seconds_to_us(
        receipt(&parameters["Chaos2_4_CD"]["selected"])?,
        "Diabolos window",
    )?;
    if ignore.numerator == 0
        || ignore.numerator > ignore.denominator
        || powered.numerator == 0
        || powered.numerator > powered.denominator
        || duration_us == 0
    {
        return Err("Diabolos Chaos-ignore units are unsupported".into());
    }
    Ok((
        GearProcConfig::DiabolosChaosIgnore {
            chaos_res_ignore: ignore,
            powered_chaos_res_ignore: powered,
            duration_us,
        },
        native,
    ))
}

pub(crate) fn project_equipped(
    tables: &BTreeMap<String, Value>,
    actor: &mut GameActorConfig,
    build: &Value,
) -> Result<Option<Value>, String> {
    super::super::projection::FourPiece {
        id: "set:Suit1",
        label: "Diabolos",
        matches: |proc| matches!(proc, GearProcConfig::DiabolosChaosIgnore { .. }),
    }
    .project_verified(actor, build, || compile(tables))
}
