use crate::build::{integer, ratio, receipt};
use crate::simulation::{GameActorConfig, GearProcConfig};
use serde_json::Value;
use std::collections::BTreeMap;

pub(crate) fn compile(tables: &BTreeMap<String, Value>) -> Result<(GearProcConfig, Value), String> {
    let native = ntesim_data::set_passive_values::quiet_manor(tables)?;
    let parameters = &native["parameters"];
    let bonus = ratio(receipt(&parameters["Psychically_4"]["selected"])?)?;
    let duration = integer(
        &parameters["Psychically_4_CD"]["selected"],
        "Quiet Manor duration",
    )?;
    let cap = integer(
        &parameters["Psychically_4_stack"]["selected"],
        "Quiet Manor cap",
    )?;
    if bonus.numerator == 0
        || bonus.numerator > bonus.denominator
        || duration == 0
        || !(1..=64).contains(&cap)
    {
        return Err("Quiet Manor native ratio, seconds or stack units are unsupported".into());
    }
    Ok((
        GearProcConfig::QuietManorMental {
            mental_bonus_per_stack: bonus,
            duration_us: duration
                .checked_mul(1_000_000)
                .ok_or("Quiet Manor duration overflow")?,
            max_stacks: cap as u32,
        },
        native,
    ))
}

pub(crate) fn project_equipped(
    tables: &BTreeMap<String, Value>,
    actor: &mut GameActorConfig,
    build_report: &Value,
) -> Result<Option<Value>, String> {
    super::super::projection::FourPiece {
        id: "set:Suit12",
        label: "Quiet Manor",
        matches: |proc| matches!(proc, GearProcConfig::QuietManorMental { .. }),
    }
    .project_declared(actor, build_report, || compile(tables))
}
