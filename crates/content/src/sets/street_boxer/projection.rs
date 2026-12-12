use crate::build::{ratio, receipt, weapon_seconds_to_us};
use crate::simulation::{GameActorConfig, GearProcConfig};
use serde_json::Value;
use std::collections::BTreeMap;

pub(crate) fn compile(
    tables: &BTreeMap<String, Value>,
    baseline_in_stats: bool,
) -> Result<(GearProcConfig, Value), String> {
    let native = ntesim_data::set_passive_values::street_boxer(tables)?;
    let parameters = &native["parameters"];
    let crit = ratio(receipt(&parameters["Lakshana_4_1"]["selected"])?)?;
    let powered = ratio(receipt(&parameters["Lakshana_4_2"]["selected"])?)?;
    let duration_us = weapon_seconds_to_us(
        receipt(&parameters["Lakshana_4_CD"]["selected"])?,
        "Street Boxer window",
    )?;
    if crit.numerator == 0
        || crit.numerator > crit.denominator
        || powered.numerator == 0
        || powered.numerator > powered.denominator
        || duration_us == 0
    {
        return Err("Street Boxer crit-bonus units are unsupported".into());
    }
    Ok((
        GearProcConfig::StreetBoxerCrit {
            crit_rate_bonus: crit,
            powered_crit_rate_bonus: powered,
            duration_us,
            baseline_in_stats,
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
        id: "set:Suit5",
        label: "Street Boxer",
        matches: |proc| matches!(proc, GearProcConfig::StreetBoxerCrit { .. }),
    }
    .project_verified(actor, build, || compile(tables, true))
}
