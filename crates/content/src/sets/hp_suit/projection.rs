use crate::build::{integer, ratio, receipt};
use crate::simulation::{GameActorConfig, GearProcConfig};
use serde_json::Value;
use std::collections::BTreeMap;

pub(crate) fn compile(tables: &BTreeMap<String, Value>) -> Result<(GearProcConfig, Value), String> {
    let native = ntesim_data::set_passive_values::hp_suit(tables)?;
    let parameters = &native["parameters"];
    let bonus = ratio(receipt(&parameters["Hpsuit_4_HpMaxUp"]["selected"])?)?;
    let duration = integer(&parameters["Hpsuit_4_CD"]["selected"], "HP suit duration")?;
    if bonus.numerator == 0 || bonus.numerator > bonus.denominator || duration == 0 {
        return Err("HP suit native ratio or seconds are unsupported".into());
    }
    Ok((
        GearProcConfig::HpSuitMaxHp {
            max_hp_bonus_per_stack: bonus,
            duration_us: duration
                .checked_mul(1_000_000)
                .ok_or("HP suit duration overflow")?,
            max_stacks: 10,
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
        id: "set:Suit10",
        label: "HP suit",
        matches: |proc| matches!(proc, GearProcConfig::HpSuitMaxHp { .. }),
    }
    .project_declared(actor, build_report, || compile(tables))
}
