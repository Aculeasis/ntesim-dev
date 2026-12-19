use super::*;
use crate::simulation::GameActorConfig;

pub(crate) struct StaticHpRequest<'a> {
    pub(crate) tables: &'a BTreeMap<String, Value>,
    pub(crate) schema_version: u32,
    pub(crate) content_id: &'a str,
    pub(crate) weapon_id: &'a str,
    pub(crate) refinement: u32,
    pub(crate) team_has_three_elements: bool,
}

pub(crate) struct StaticHpContribution {
    pub(crate) bonus: ExactFraction,
    pub(crate) parameter: Value,
    pub(crate) native_report: Value,
    pub(crate) settlement: &'static str,
    pub(crate) with_awakening_settlement: &'static str,
    pub(crate) studio: Option<StudioStaticHpEvidence>,
}

pub(crate) struct StudioStaticHpEvidence {
    pub(crate) id: &'static str,
    pub(crate) settlement: &'static str,
}

pub(crate) fn add_base_hp_ratio(
    derived_hp: ExactFraction,
    native_base_hp: ExactFraction,
    hp_ratio: ExactFraction,
) -> Result<ExactFraction, String> {
    derived_hp.add(native_base_hp.mul(hp_ratio)?)
}

pub(crate) fn weapon_wearer_item<'a>(
    tables: &'a BTreeMap<String, Value>,
    character_id: &str,
    native_id: &str,
    label: &str,
) -> Result<&'a serde_json::Map<String, Value>, String> {
    let character = ntesim_data::character::definition(character_id)?;
    let item = ntesim_data::weapon_definitions::lookup(tables, native_id)?
        .1
        .as_object()
        .ok_or_else(|| format!("{label} weapon row {native_id} malformed"))?;
    let group = |value: &Value| -> Result<String, String> {
        let group = value
            .as_str()
            .ok_or_else(|| format!("{label} native group missing"))?;
        if !matches!(
            group,
            "ECharacterGroupType::CHARACTER_GROUP_TYPE_ONE"
                | "ECharacterGroupType::CHARACTER_GROUP_TYPE_TWO"
                | "ECharacterGroupType::CHARACTER_GROUP_TYPE_THREE"
                | "ECharacterGroupType::CHARACTER_GROUP_TYPE_FOUR"
                | "ECharacterGroupType::CHARACTER_GROUP_TYPE_FIVE"
        ) {
            return Err(format!("{label} unsupported native group"));
        }
        Ok(group.into())
    };
    if group(&item["ElementData"]["ApplyGroupType"])? != character.weapon_group.native_key() {
        return Err(format!("{label} group is incompatible with the wearer"));
    }
    Ok(item)
}

pub(crate) struct StaticHpWeapon {
    pub bonus: Ratio,
    pub report: Value,
}

pub(crate) fn compile_static_hp_weapon(
    tables: &BTreeMap<String, Value>,
    schema_version: u32,
    content_id: &str,
    character_id: &str,
    weapon_id: &str,
    refinement: u32,
) -> Result<Option<StaticHpWeapon>, String> {
    let (native_id, label, expected, hp_parameter) =
        if weapon_id.eq_ignore_ascii_case("weapon:fork_yuren") {
            (
                "fork_yuren",
                "Rainman",
                crate::weapons::yuren::projection::PARAMETERS,
                "buff_bowenchanggui_HP",
            )
        } else if weapon_id.eq_ignore_ascii_case("weapon:fork_Nakupeda") {
            (
                "fork_Nakupeda",
                "Nacupeda",
                crate::weapons::nakupeda::projection::PARAMETERS,
                "buff_Nakipeda_Hp",
            )
        } else {
            return Ok(None);
        };
    weapon_wearer_item(tables, character_id, native_id, label)?;
    let native = ntesim_data::weapon_passive_values::compile(
        tables,
        &ntesim_data::weapon_passive_values::Request {
            schema_version,
            content_id: content_id.into(),
            weapon_id: weapon_id.into(),
            refinement,
        },
    )?;
    let parameters = WeaponParameters::new(&native, expected, label)?;
    let bonus = ratio(parameters.fraction(hp_parameter)?)?;
    let parameter = native["parameters"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| {
            p["name_id"]
                .as_str()
                .is_some_and(|id| id.eq_ignore_ascii_case(hp_parameter))
        })
        .unwrap()
        .clone();
    Ok(Some(StaticHpWeapon {
        bonus,
        report: json!({"weapon_id":weapon_id,"refinement":refinement,
            "hp_bonus":bonus,"native_parameter":parameter,"native_parameter_report":native}),
    }))
}

/// Item-first projections require the wearer's exact group but do not validate
/// the group vocabulary before comparing it (unlike weapon_wearer_item).
pub(crate) fn equipped_item<'a>(
    tables: &'a BTreeMap<String, Value>,
    actor: &GameActorConfig,
    id: &str,
    label: &str,
) -> Result<&'a serde_json::Map<String, Value>, String> {
    let item = ntesim_data::weapon_definitions::lookup(tables, id)?
        .1
        .as_object()
        .ok_or_else(|| format!("{label} native item row missing"))?;
    let character = ntesim_data::character::definition(&actor.character_id)?;
    let group = item["ElementData"]["ApplyGroupType"]
        .as_str()
        .ok_or_else(|| format!("{label} item group missing"))?;
    if group != character.weapon_group.native_key() {
        return Err(format!("{label} group is incompatible with the wearer"));
    }
    Ok(item)
}

pub(crate) fn require_nonexclusive(
    item: &serde_json::Map<String, Value>,
    label: &str,
) -> Result<(), String> {
    let exclusive = item["ElementData"]["ExclusiveCharacterIDArray"]
        .as_array()
        .ok_or_else(|| format!("{label} exclusive character list missing"))?;
    if !exclusive.is_empty()
        || item["ElementData"]["ExclusiveDesc"]["CultureInvariantString"].is_string()
    {
        return Err(format!(
            "{label} frozen item has unsupported exclusive-character data"
        ));
    }
    Ok(())
}

pub(crate) fn upgrade_description<'a>(
    tables: &'a BTreeMap<String, Value>,
    item: &serde_json::Map<String, Value>,
    tier: u32,
    label: &str,
) -> Result<&'a serde_json::Map<String, Value>, String> {
    let pack = item["ElementData"]["UpgradeStarPackID"]
        .as_str()
        .ok_or_else(|| format!("{label} upgrade pack missing"))?;
    let row = format!("{pack}_{tier}");
    ntesim_data::weapon_refinements::lookup(tables, &row)?
        .1
        .as_object()
        .ok_or_else(|| format!("{label} native upgrade row missing"))
}

pub(crate) struct WeaponParameters<'a> {
    values: &'a [Value],
    label: &'a str,
}

impl<'a> WeaponParameters<'a> {
    pub(crate) fn read(native: &'a Value, label: &'a str) -> Result<Self, String> {
        let values = native["parameters"]
            .as_array()
            .ok_or_else(|| format!("{label} parameters missing"))?;
        Ok(Self { values, label })
    }

    fn validate(&self, valid: bool) -> Result<(), String> {
        if valid {
            Ok(())
        } else {
            Err(format!(
                "unsupported {} parameters or unit hint",
                self.label
            ))
        }
    }

    /// Indexed bindings require the declared order as well as the unit hints.
    pub(crate) fn ordered(&self, expected: &[(&str, bool)]) -> Result<&'a [Value], String> {
        self.validate(
            self.values.len() == expected.len()
                && self
                    .values
                    .iter()
                    .zip(expected)
                    .all(|(value, (name, percent))| {
                        value["name_id"]
                            .as_str()
                            .is_some_and(|id| id.eq_ignore_ascii_case(name))
                            && value["b_is_percent"] == *percent
                    }),
        )?;
        Ok(self.values)
    }

    /// Some native compilers only check supplied rows. Missing names are
    /// diagnosed later in projection order, even when two rows have the same ID.
    pub(crate) fn check_members(&self, expected: &[(&str, bool)]) -> Result<(), String> {
        self.validate(
            self.values.len() == expected.len()
                && self.values.iter().all(|value| {
                    value["name_id"]
                        .as_str()
                        .and_then(|id| {
                            expected
                                .iter()
                                .find(|(name, _)| id.eq_ignore_ascii_case(name))
                        })
                        .is_some_and(|(_, percent)| value["b_is_percent"] == *percent)
                }),
        )
    }

    pub(crate) fn exact_name(&self, name: &str) -> Result<ExactFraction, String> {
        let value = self
            .values
            .iter()
            .find(|v| v["name_id"].as_str() == Some(name))
            .ok_or_else(|| format!("{} required parameter {name} missing", self.label))?;
        receipt(&value["selected"]["value"])
    }

    pub(crate) fn with_unit(&self, name: &str, percent: bool) -> Result<ExactFraction, String> {
        let value = self.named(name)?;
        if value["b_is_percent"] != percent {
            return Err(format!("unsupported {} unit hint for {name}", self.label));
        }
        receipt(&value["selected"]["value"])
    }

    pub(crate) fn new(
        native: &'a Value,
        expected: &[(&str, bool)],
        label: &'a str,
    ) -> Result<Self, String> {
        let result = Self::read(native, label)?;
        result.validate(
            result.values.len() == expected.len()
                && expected.iter().all(|(name, percent)| {
                    result
                        .values
                        .iter()
                        .filter(|value| {
                            value["name_id"]
                                .as_str()
                                .is_some_and(|id| id.eq_ignore_ascii_case(name))
                                && value["b_is_percent"] == *percent
                        })
                        .count()
                        == 1
                }),
        )?;
        Ok(result)
    }

    fn named(&self, name: &str) -> Result<&'a Value, String> {
        self.values
            .iter()
            .find(|value| {
                value["name_id"]
                    .as_str()
                    .is_some_and(|id| id.eq_ignore_ascii_case(name))
            })
            .ok_or_else(|| format!("{} required parameter {name} missing", self.label))
    }

    pub(crate) fn selected(&self, name: &str) -> Result<&'a Value, String> {
        Ok(&self.named(name)?["selected"]["value"])
    }

    pub(crate) fn fraction(&self, name: &str) -> Result<ExactFraction, String> {
        receipt(self.selected(name)?)
    }
}

pub(crate) fn integral_micros(
    seconds: ExactFraction,
    invalid: &str,
    overflow: &str,
) -> Result<u64, String> {
    let micros = seconds.mul(ExactFraction::new(1_000_000, 1)?)?;
    if micros.denominator != 1 || micros.is_zero() {
        return Err(invalid.into());
    }
    u64::try_from(micros.numerator).map_err(|_| overflow.into())
}

pub(crate) fn weapon_seconds_to_us(seconds: ExactFraction, label: &str) -> Result<u64, String> {
    integral_micros(
        seconds,
        &format!("{label} requires positive integral microseconds without rounding"),
        &format!("{label} exceeds u64"),
    )
}

pub(crate) fn compile_weapon_values(
    tables: &BTreeMap<String, Value>,
    schema_version: u32,
    content_id: &str,
    actor: &GameActorConfig,
) -> Result<Value, String> {
    ntesim_data::weapon_passive_values::compile(
        tables,
        &ntesim_data::weapon_passive_values::Request {
            schema_version,
            content_id: content_id.into(),
            weapon_id: actor.weapon_id.clone(),
            refinement: actor.weapon_tier,
        },
    )
}

pub(crate) fn native_description(description: &Value) -> Value {
    json!({
        "key": description["Key"],
        "localized": description["LocalizedString"],
    })
}

pub(crate) fn finish_weapon_projection(
    actor: &mut GameActorConfig,
    positions: &[usize],
    proc: GearProcConfig,
    native: Value,
    metadata: Value,
) -> Result<Value, String> {
    let replaced = positions
        .first()
        .map(|index| {
            serde_json::to_value(&actor.gear_procs[*index]).map_err(|error| error.to_string())
        })
        .transpose()?;
    let mut report = json!({
        "slot": actor.slot,
        "weapon_id": actor.weapon_id,
        "refinement": actor.weapon_tier,
        "replaced_proc": replaced,
        "compiled_proc": proc,
        "native_parameter_report": native,
    });
    report.as_object_mut().unwrap().extend(
        metadata
            .as_object()
            .ok_or("weapon projection metadata must be an object")?
            .clone(),
    );
    if let Some(index) = positions.first() {
        actor.gear_procs[*index] = proc;
    } else {
        actor.gear_procs.push(proc);
    }
    Ok(report)
}
