use super::*;

#[derive(Clone, Copy)]
pub(crate) struct CharacterStaticHp {
    pub(crate) bonus: Ratio,
    pub(crate) native_source: &'static str,
    pub(crate) studio_source: &'static str,
    pub(crate) missing_base_hp: &'static str,
    pub(crate) settlement: &'static str,
}

pub(crate) fn project_max_hp(
    base_hp: u64,
    hp_percent: Ratio,
    hp_flat: Ratio,
) -> Result<u64, String> {
    let base = ExactFraction::new(u128::from(base_hp), 1)?;
    let percent = ExactFraction::from_ratio(hp_percent)?;
    base.mul(ExactFraction::new(1, 1)?.add(percent)?)?
        .add(ExactFraction::from_ratio(hp_flat)?)?
        .round_u64()
}

pub(super) const STATIC_ATTRIBUTES: &[&str] = &[
    "AtkBase",
    "AtkUp",
    "AtkAdd",
    "HPMaxBase",
    "HPMaxUp",
    "HPMaxAdd",
    "DefBase",
    "DefUp",
    "DefAdd",
    "CritBase",
    "CritDamageBase",
    "HealUp",
    "ShieldEfficiency",
    "UnbalAccrueEfficiencyBase",
    "UnbalIntensityBase",
    "MagBase",
    "DamageUpPsychicallyBase",
    "DamageUpGeneralBase",
    "DamageUpChaosBase",
    "DamageUpCosmosBase",
    "DamageUpIncantationBase",
    "DamageUpLakshanaBase",
    "DamageUpNatureBase",
    "DamageUpPsycheBase",
    "ChargeMax",
    "ChargeGetEfficiencyBase",
];

pub const ELEMENT_ATTRIBUTES: [(&str, &str); 6] = [
    ("CHAOS", "DamageUpChaosBase"),
    ("COSMOS", "DamageUpCosmosBase"),
    ("INCANTATION", "DamageUpIncantationBase"),
    ("LAKSHANA", "DamageUpLakshanaBase"),
    ("NATURE", "DamageUpNatureBase"),
    ("PSYCHE", "DamageUpPsycheBase"),
];

pub fn element_attribute(element: &str) -> Result<&'static str, String> {
    element
        .strip_prefix("ECharacterElementType::CHARACTER_ELEMENT_TYPE_")
        .and_then(|key| ELEMENT_ATTRIBUTES.iter().find(|row| row.0 == key))
        .map(|row| row.1)
        .ok_or_else(|| "unsupported or missing native character element".into())
}

pub fn project(report: &Value, element: &str) -> Result<GameActorStaticStats, String> {
    if !ELEMENT_ATTRIBUTES
        .iter()
        .any(|(_, property)| *property == element)
    {
        return Err("unsupported native element attribute".into());
    }
    let attribute = |name: &str| receipt(&report["known_attributes"][name]["receipt"]);
    if !attribute("DamageUpNormalBase")?.is_zero() {
        return Err("unsupported typed build damage bonus DamageUpNormalBase".into());
    }
    StaticReceipts::Native(report).project()
}

/// Native build receipts wrap each value and require a complete stat sheet.
/// Studio additions are sparse. Both paths settle the same runtime stats.
pub(super) enum StaticReceipts<'a> {
    Native(&'a Value),
    Studio {
        attributes: &'a Value,
        derived: &'a Value,
        base: &'a BTreeMap<String, u64>,
    },
}

impl StaticReceipts<'_> {
    fn attribute(&self, name: &str, required: bool) -> Result<ExactFraction, String> {
        let value = match self {
            Self::Native(report) => report["known_attributes"].get(name).map(|v| &v["receipt"]),
            Self::Studio { attributes, .. } => attributes.get(name),
        };
        match value {
            None if !required => ExactFraction::new(0, 1),
            _ => receipt(value.unwrap_or(&Value::Null)),
        }
    }

    pub(super) fn project(self) -> Result<GameActorStaticStats, String> {
        let native = matches!(self, Self::Native(_));
        let bonus = |name| self.attribute(name, native);
        let optional = |name| ratio(self.attribute(name, false)?);
        let required = |name| ratio(self.attribute(name, true)?);
        let derived = match &self {
            Self::Native(report) => &report["known_derived_stats"],
            Self::Studio { derived, .. } => *derived,
        };
        let hp_percent = bonus("HPMaxUp")?;
        let hp_flat = bonus("HPMaxAdd")?;
        Ok(GameActorStaticStats {
            base_atk: match &self {
                Self::Native(report) => integer(&report["base_atk"], "base ATK")?,
                Self::Studio { base, .. } => base["atk"],
            },
            atk: ratio(receipt(&derived["atk_receipt"])?)?,
            hp: nearest_integer(&derived["hp_receipt"], "HP")?,
            base_hp: Some(match &self {
                Self::Native(report) => integer(
                    &report["known_attributes"]["HPMaxBase"]["receipt"],
                    "base HP",
                )?,
                Self::Studio { base, .. } => base["hp"],
            }),
            hp_percent: ratio(hp_percent)?,
            hp_flat: ratio(hp_flat)?,
            def: nearest_integer(&derived["def_receipt"], "DEF")?,
            base_def: Some(match &self {
                Self::Native(report) => integer(
                    &report["known_attributes"]["DefBase"]["receipt"],
                    "base DEF",
                )?,
                Self::Studio { base, .. } => base["def"],
            }),
            def_percent: ratio(bonus("DefUp")?)?,
            def_flat: ratio(bonus("DefAdd")?)?,
            crit_rate: required("CritBase")?,
            crit_damage_bonus: required("CritDamageBase")?,
            mental_damage_bonus: ratio(bonus("DamageUpPsychicallyBase")?)?,
            healing_bonus: optional("HealUp")?,
            shield_bonus: optional("ShieldEfficiency")?,
            break_intensity: required("UnbalIntensityBase")?,
            cycle_intensity: optional("MagBase")?,
            break_efficiency_multiplier: required("UnbalAccrueEfficiencyBase")?,
            damage_bonus: ratio(bonus("DamageUpGeneralBase")?)?,
            elemental_bonuses: ELEMENT_ATTRIBUTES
                .iter()
                .map(|(element, property)| Ok(((*element).into(), ratio(bonus(property)?)?)))
                .collect::<Result<_, String>>()?,
            elemental_bonus: Ratio::zero(),
        })
    }
}

pub(super) fn project_equipped_charge_efficiency(
    tables: &BTreeMap<String, Value>,
    content_id: &str,
    actor: &mut crate::simulation::GameActorConfig,
    report: &Value,
) -> Result<Value, String> {
    let static_charge = crate::weapons::good_boy::projection::static_charge(
        tables,
        content_id,
        Some(&actor.weapon_id),
        actor.weapon_tier,
    )?;
    project_charge_efficiency(actor, report, static_charge)
}

pub(super) fn project_charge_efficiency(
    actor: &mut crate::simulation::GameActorConfig,
    report: &Value,
    static_weapon: Option<Value>,
) -> Result<Value, String> {
    let attribute = &report["known_attributes"]["ChargeGetEfficiencyBase"];
    let mut exact = receipt(&attribute["receipt"])?;
    if let Some(weapon) = &static_weapon {
        let bonus: Ratio = serde_json::from_value(weapon["charge_efficiency_bonus"].clone())
            .map_err(|e| e.to_string())?;
        exact = exact.add(ExactFraction::from_ratio(bonus)?)?;
    }
    let multiplier = ratio(exact)?;
    let proc = GearProcConfig::ChargeEfficiency { multiplier };
    crate::gear::validate_charge_multiplier(multiplier)?;
    let previous = actor
        .gear_procs
        .iter()
        .filter(|proc| matches!(proc, GearProcConfig::ChargeEfficiency { .. }))
        .cloned()
        .collect::<Vec<_>>();
    if previous.len() > 1 {
        return Err("duplicate charge efficiency proc in native build projection".into());
    }
    actor
        .gear_procs
        .retain(|proc| !matches!(proc, GearProcConfig::ChargeEfficiency { .. }));
    if multiplier.numerator != multiplier.denominator {
        actor.gear_procs.push(proc);
    }
    let mut result = json!({
        "multiplier": multiplier,
        "native_attribute": attribute,
        "replaced_procs": previous,
    });
    if let Some(weapon) = static_weapon {
        result["static_weapon"] = weapon;
    }
    Ok(result)
}
