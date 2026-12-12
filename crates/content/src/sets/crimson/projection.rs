use crate::build::{integer, ratio, receipt};
use crate::simulation::{GameActorConfig, GearProcConfig};
use serde_json::Value;
use std::collections::BTreeMap;

pub(crate) fn compile(tables: &BTreeMap<String, Value>) -> Result<(GearProcConfig, Value), String> {
    let native = ntesim_data::set_passive_values::crimson(tables)?;
    let parameters = &native["parameters"];
    let bonus = ratio(receipt(&parameters["Incantation_4_1"]["selected"])?)?;
    let cap = integer(&parameters["Incantation_4_2"]["selected"], "Crimson cap")?;
    let duration = integer(
        &parameters["Incantation_4_3"]["selected"],
        "Crimson duration",
    )?;
    if bonus.numerator == 0
        || bonus.numerator > bonus.denominator
        || duration == 0
        || !(1..=64).contains(&cap)
    {
        return Err("Crimson native ratio, seconds or stack units are unsupported".into());
    }
    Ok((
        GearProcConfig::CrimsonAtk {
            atk_bonus_per_stack: bonus,
            duration_us: duration
                .checked_mul(1_000_000)
                .ok_or("Crimson duration overflow")?,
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
        id: "set:Suit4",
        label: "Crimson",
        matches: |proc| matches!(proc, GearProcConfig::CrimsonAtk { .. }),
    }
    .project_declared(actor, build_report, || compile(tables))
}
