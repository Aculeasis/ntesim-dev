use crate::build::{ratio, receipt};
use crate::simulation::{GameActorConfig, GearProcConfig};
use serde_json::Value;
use std::collections::BTreeMap;

pub(crate) fn compile(tables: &BTreeMap<String, Value>) -> Result<(GearProcConfig, Value), String> {
    let native = ntesim_data::set_passive_values::devils_blood(tables)?;
    let parameters = &native["parameters"];
    let base = ratio(receipt(&parameters["Psyche_4_1"]["selected"])?)?;
    let affected = ratio(receipt(&parameters["Psyche_4_2"]["selected"])?)?;
    if [base, affected]
        .iter()
        .any(|value| value.numerator == 0 || value.numerator > value.denominator)
    {
        return Err("Devil's Blood damage-bonus units are unsupported".into());
    }
    Ok((
        GearProcConfig::DevilsBloodDamage {
            damage_bonus: base,
            affected_bonus: affected,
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
        id: "set:Suit3",
        label: "Devil's Blood",
        matches: |proc| matches!(proc, GearProcConfig::DevilsBloodDamage { .. }),
    }
    .project_verified(actor, build, || compile(tables))
}
