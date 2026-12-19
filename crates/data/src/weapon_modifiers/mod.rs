//! Exact static values reached by supported weapon level/terminal-stage packs.
//! Only consumed attack and secondary-stat channels are stored. Unreferenced
//! upgrade groups and source SortKey fields remain outside the runtime package.
use crate::native::{Scalar, Table, apply_additive_pack, table_evidence};
use serde_json::{Value, json};
use std::{collections::BTreeMap, sync::OnceLock};

mod breakthrough;
mod levels;

pub const TABLE_NAME: &str = "typed_weapon_modifiers";
pub const SOURCE_ID: &str = "table:typed_weapon_modifiers";
const OVERLAY_TABLE: &str = "DT_ForkModifyData";

struct LevelGroup {
    prefix: &'static str,
    attack: [u16; 80],
}

struct BreakthroughGroup {
    prefix: &'static str,
    attack: [u16; 7],
    secondary: SecondaryStat,
    /// Native property units multiplied by 10,000; BI remains points, while
    /// the ratio channels remain fractions. This is exact decimal storage.
    ten_thousandths: [u32; 7],
}

enum SecondaryStat {
    AttackRatio,
    EnergyGainRatio,
    CritRate,
    CritDamage,
    DefenseRatio,
    HealthRatio,
    BreakIntensity,
}

impl SecondaryStat {
    fn native_key(&self) -> &'static str {
        match self {
            Self::AttackRatio => "AtkUp",
            Self::EnergyGainRatio => "ChargeGetEfficiencyBase",
            Self::CritRate => "CritBase",
            Self::CritDamage => "CritDamageBase",
            Self::DefenseRatio => "DefUp",
            Self::HealthRatio => "HPMaxUp",
            Self::BreakIntensity => "UnbalIntensityBase",
        }
    }
}

fn modifier(attribute: &str, value: Value) -> Value {
    json!({"ModifierOp":"EModifyModOp::MODIFY_MODOP_ADDITIVE",
        "PropName":attribute,"PropValue":value})
}

fn pack(modifiers: Vec<Value>) -> Value {
    json!({"ConditionArray":[],"ModifyData":modifiers})
}

pub fn transport() -> &'static Value {
    static VALUE: OnceLock<Value> = OnceLock::new();
    VALUE.get_or_init(|| {
        let mut rows = BTreeMap::new();
        for group in levels::GROUPS {
            for (index, attack) in group.attack.iter().enumerate() {
                rows.insert(
                    format!("{}_lv{}", group.prefix, index + 1),
                    pack(vec![modifier("AtkBase", json!(attack))]),
                );
            }
        }
        for group in breakthrough::GROUPS {
            for (stage, attack) in group.attack.iter().enumerate() {
                rows.insert(
                    format!("{}_stage{stage}", group.prefix),
                    pack(vec![
                        modifier("AtkBase", json!(attack)),
                        modifier(
                            group.secondary.native_key(),
                            crate::native::decimal::<4>(group.ten_thousandths[stage]),
                        ),
                    ]),
                );
            }
        }
        json!({"schema_version":1,"source_id":SOURCE_ID,"rows":rows})
    })
}

#[cfg(test)]
fn table(tables: &BTreeMap<String, Value>) -> Result<Table<'_>, String> {
    Table::with_overlay(tables, OVERLAY_TABLE, TABLE_NAME, transport)
}

pub(crate) struct ModifierPack {
    pub id: String,
    pub attributes: BTreeMap<String, Scalar>,
    pub modifiers: Value,
    pub evidence: Value,
}

pub(crate) fn compile_pack(
    tables: &BTreeMap<String, Value>,
    id: &str,
) -> Result<ModifierPack, String> {
    if let Some(value) = tables.get(OVERLAY_TABLE) {
        let table = Table::new(OVERLAY_TABLE, value)?;
        let (id, row) = table.lookup(id)?;
        let mut attributes = BTreeMap::new();
        apply_additive_pack(&mut attributes, row)?;
        return Ok(ModifierPack {
            id: id.into(),
            attributes,
            modifiers: row["ModifyData"].clone(),
            evidence: table.evidence(id),
        });
    }

    let missing = || format!("missing native constant row {TABLE_NAME}:{id}");
    let (prefix, coordinate) = id.rsplit_once('_').ok_or_else(missing)?;
    let coordinate = coordinate.to_ascii_lowercase();
    let (canonical, values) = if let Some(level) = coordinate.strip_prefix("lv") {
        let level = level.parse::<usize>().map_err(|_| missing())?;
        let group = levels::GROUPS
            .iter()
            .find(|group| group.prefix.eq_ignore_ascii_case(prefix))
            .ok_or_else(missing)?;
        let attack = level
            .checked_sub(1)
            .and_then(|index| group.attack.get(index))
            .filter(|_| coordinate == format!("lv{level}"))
            .ok_or_else(missing)?;
        (
            format!("{}_lv{level}", group.prefix),
            vec![(
                "AtkBase",
                Scalar::new(u128::from(*attack), 1),
                json!(attack),
            )],
        )
    } else if let Some(stage) = coordinate.strip_prefix("stage") {
        let stage = stage.parse::<usize>().map_err(|_| missing())?;
        let group = breakthrough::GROUPS
            .iter()
            .find(|group| group.prefix.eq_ignore_ascii_case(prefix))
            .ok_or_else(missing)?;
        let attack = group
            .attack
            .get(stage)
            .filter(|_| coordinate == format!("stage{stage}"))
            .ok_or_else(missing)?;
        let secondary = group.ten_thousandths[stage];
        (
            format!("{}_stage{stage}", group.prefix),
            vec![
                (
                    "AtkBase",
                    Scalar::new(u128::from(*attack), 1),
                    json!(attack),
                ),
                (
                    group.secondary.native_key(),
                    Scalar::new(u128::from(secondary), 10_000),
                    crate::native::decimal::<4>(secondary),
                ),
            ],
        )
    } else {
        return Err(missing());
    };
    let attributes = values
        .iter()
        .map(|(name, value, _)| ((*name).into(), *value))
        .collect();
    // Raw modifier numbers are report evidence, never computational inputs.
    let modifiers = json!(
        values
            .into_iter()
            .map(|(name, _, value)| modifier(name, value))
            .collect::<Vec<_>>()
    );
    let evidence = table_evidence(TABLE_NAME, &canonical);
    Ok(ModifierPack {
        id: canonical,
        attributes,
        modifiers,
        evidence,
    })
}

/// Explicit test/research overlay; no absent rows/fields merge with defaults.
pub fn overlay() -> Value {
    let mut value = transport().clone();
    value["source_id"] = json!("table:DT_ForkModifyData");
    value
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn typed_pack_projection_matches_every_transport_coordinate() {
        let tables = BTreeMap::new();
        for (id, row) in transport()["rows"].as_object().unwrap() {
            let pack = compile_pack(&tables, &id.to_ascii_uppercase()).unwrap();
            assert_eq!(pack.id, *id);
            assert_eq!(pack.modifiers, row["ModifyData"]);
            assert_eq!(
                json!(pack.attributes),
                json!(crate::native::additive_pack_receipts(row).unwrap())
            );
        }
        for id in [
            "Fork_rank5_1_lv0",
            "Fork_rank5_1_lv01",
            "Fork_rank5_1_lv81",
            "fork_Rose_rank5_stage07",
        ] {
            assert!(compile_pack(&tables, id).is_err(), "{id}");
        }
    }

    #[test]
    fn retained_values_are_exactly_the_reached_level_and_terminal_packs() {
        let required = [
            crate::weapon_upgrade_levels::transport(),
            crate::weapon_breakthrough::transport(),
        ]
        .into_iter()
        .flat_map(|value| value["rows"].as_object().unwrap().values())
        .map(|row| {
            row.get("ModifyPack")
                .or_else(|| row.get("ModifyPackID"))
                .unwrap()
                .as_str()
                .unwrap()
                .to_ascii_lowercase()
        })
        .collect::<BTreeSet<_>>();
        let rows = transport()["rows"].as_object().unwrap();
        assert_eq!(rows.len(), 1171);
        assert_eq!(
            required,
            rows.keys().map(|key| key.to_ascii_lowercase()).collect()
        );
        for row in rows.values() {
            assert_eq!(row.as_object().unwrap().len(), 2);
            assert_eq!(row["ConditionArray"], json!([]));
            for entry in row["ModifyData"].as_array().unwrap() {
                assert_eq!(entry.as_object().unwrap().len(), 3);
            }
        }
    }

    #[test]
    fn explicit_zero_attack_is_retained_separately_from_fractional_secondary() {
        let tables = BTreeMap::new();
        let bound = table(&tables).unwrap();
        let (_, row) = bound.lookup("fork_Rose_rank5_stage0").unwrap();
        let attributes = crate::native::additive_pack_receipts(row).unwrap();
        assert_eq!(
            attributes["AtkBase"],
            json!({"numerator":"0","denominator":"1"})
        );
        assert_eq!(
            attributes["CritBase"],
            json!({"numerator":"12","denominator":"125"})
        );
        assert_eq!(row["ModifyData"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn explicit_overlay_keeps_absence_zero_and_source_checks() {
        let mut value = overlay();
        value["rows"]
            .as_object_mut()
            .unwrap()
            .remove("Fork_rank5_1_lv80");
        let mut tables = BTreeMap::from([(OVERLAY_TABLE.into(), value)]);
        assert!(table(&tables).unwrap().lookup("Fork_rank5_1_lv80").is_err());
        tables.get_mut(OVERLAY_TABLE).unwrap()["rows"]["Fork_rank5_1_lv1"]["ModifyData"][0]["PropValue"] =
            json!(0);
        let bound = table(&tables).unwrap();
        let (_, row) = bound.lookup("Fork_rank5_1_lv1").unwrap();
        assert_eq!(
            crate::native::additive_pack_receipts(row).unwrap()["AtkBase"],
            json!({"numerator":"0","denominator":"1"})
        );
        tables.get_mut(OVERLAY_TABLE).unwrap()["source_id"] = json!(SOURCE_ID);
        assert!(table(&tables).is_err());
    }
}
