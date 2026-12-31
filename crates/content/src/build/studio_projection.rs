//! The studio prepares declarations; this shared Rust path owns their stat math.
use super::*;
use ntesim_data::native::Scalar;

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BaseOverrides {
    pub atk: Option<u64>,
    pub hp: Option<u64>,
    pub def: Option<u64>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    #[serde(default)]
    pub slot: usize,
    pub content_id: String,
    pub character_id: String,
    pub level: u32,
    #[serde(default)]
    pub awakening: ntesim_data::AwakeningSelection,
    pub max_level: Option<u32>,
    pub weapon_id: Option<String>,
    pub weapon_level: Option<u32>,
    pub weapon_max_level: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weapon_fons: Option<u64>,
    pub refinement: u32,
    pub set_id: Option<String>,
    pub set_count: u32,
    #[serde(default)]
    pub base_overrides: BaseOverrides,
    #[serde(default)]
    pub additive_stats: BTreeMap<String, Ratio>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Response {
    pub decomposition: super::BuildDecomposition,
    pub static_stats: GameActorStaticStats,
    pub energy_capacity: u64,
    pub charge_efficiency: Ratio,
    pub base: BTreeMap<String, u64>,
    pub evidence: Value,
    pub unmodeled_attributes: BTreeMap<String, Value>,
    /// Frozen per-ability native labels for studio presentation and diagnosis.
    /// GameplayTag is retained verbatim and does not define UI primary slots.
    pub native_action_metadata: Value,
    pub public_actions: BTreeMap<String, super::public_actions::PublicAction>,
    pub equipment_projection: super::studio_equipment::EquipmentProjection,
    pub stochastic_crit: crate::simulation::StochasticCritPolicy,
}

fn exact_receipt(value: Ratio) -> Result<Value, String> {
    let value = ExactFraction::from_ratio(value)?;
    Ok(
        json!({"numerator":value.numerator.to_string(), "denominator":value.denominator.to_string()}),
    )
}

fn additive_scalar(value: ExactFraction) -> Result<Scalar, String> {
    // Preserve the runner's u64 bounds for each completed passive addition.
    ratio(value)?;
    native_scalar(value)
}

fn native_action_metadata(
    content_id: &str,
    tables: &BTreeMap<String, Value>,
    character_id: &str,
) -> Result<Value, String> {
    if content_id != "ntesim-current" {
        return Err(format!("unsupported studio package identity: {content_id}"));
    }
    let native = character_id
        .strip_prefix("character:")
        .ok_or("canonical character ID required")?;
    let (config_table, config_rows) = ntesim_data::character_actions::rows(tables)?;
    let (config_id, config) = config_rows
        .iter()
        .find(|(id, _)| id.eq_ignore_ascii_case(native))
        .ok_or("native action character config missing")?;
    let configured = config["CharacterAbilityList"]
        .as_array()
        .ok_or("native character actions missing")?;
    let (_, damage_rows) = ntesim_data::native_damage::rows(tables)?;
    let mut actions = BTreeMap::new();
    for (index, item) in configured.iter().enumerate() {
        let ability_id = item["Key"].as_str().ok_or("native ability key missing")?;
        let ability_index = item["Value"]["AbilityIndex"].as_u64();
        let input_role = ntesim_data::native_action_metadata::resolve_primary_role(ability_index)?;
        use crate::simulation::metadata::{InputActionRole, PrimaryActionSlot};
        let input_role_name = InputActionRole::from(input_role);
        let primary_slot =
            PrimaryActionSlot::from_input_role(input_role_name).map(|slot| match slot {
                PrimaryActionSlot::Normal => "attack",
                PrimaryActionSlot::Skill => "skill",
                PrimaryActionSlot::Ultimate => "burst",
            });
        let ability_metadata = ntesim_data::native_action_metadata::resolve_ability(
            content_id,
            tables,
            character_id,
            ability_id,
        )?;
        let mut effects = BTreeMap::new();
        for effect_id in damage_rows
            .iter()
            .filter(|(_, row)| {
                row["GAName"]
                    .as_str()
                    .is_some_and(|ga| ga.eq_ignore_ascii_case(ability_id))
            })
            .map(|(id, _)| id)
        {
            effects.insert(
                effect_id.clone(),
                ntesim_data::native_action_metadata::resolve_damage_effect(
                    content_id, tables, effect_id,
                )?,
            );
        }
        actions.insert(
            ability_id.to_owned(),
            json!({
                "input_role":input_role_name,
                "native_ability_index":ability_index,
                "ui_primary_slot":primary_slot,
                "ability_config_evidence":{
                    "content_id":content_id,
                    "table":config_table,
                    "row":config_id,
                    "pointer":format!("/rows/{config_id}/CharacterAbilityList/{index}/Value/AbilityIndex"),
                    "raw_action":item,
                },
                "ability_metadata":ability_metadata,
                "damage_effects":effects,
            }),
        );
    }
    Ok(json!({
        "content_id":content_id,
        "character_id":character_id,
        "input_role_mapping":{"1":"normal","2":"redirect_skill","3":"ultimate","4":"qte"},
        "input_role_source":format!("{config_table}.CharacterAbilityList[].Value.AbilityIndex"),
        "gameplay_tags_are_combat_metadata_only":true,
        "actions":actions,
    }))
}

fn project_static_weapon_hp(
    tables: &BTreeMap<String, Value>,
    request: &Request,
    additives: &mut BTreeMap<String, Scalar>,
) -> Result<Option<Value>, String> {
    let static_hp_weapon = match request.weapon_id.as_deref() {
        Some(weapon_id) => super::weapon_projection::compile_static_hp_weapon(
            tables,
            1,
            &request.content_id,
            &request.character_id,
            weapon_id,
            request.refinement,
        )?,
        None => None,
    };
    if let Some(weapon) = &static_hp_weapon {
        let previous = additives
            .get("HPMaxUp")
            .copied()
            .map(native_fraction)
            .unwrap_or(ExactFraction::new(0, 1)?);
        let hp_percent = previous.add(ExactFraction::from_ratio(weapon.bonus)?)?;
        additives.insert("HPMaxUp".into(), additive_scalar(hp_percent)?);
    }
    Ok(static_hp_weapon.map(|weapon| weapon.report))
}

fn record_static_weapon_hp(
    evidence: &mut Vec<Value>,
    static_hp_weapon: Option<Value>,
    projected: &ntesim_data::stat_projection::Projection,
) {
    if let Some(weapon) = static_hp_weapon {
        evidence.push(json!({
                "id":"weapon_static_hp_projection", "weapon":weapon,
                "native_base_hp":projected.attributes["HPMaxBase"],"native_hp_percent":projected.attributes["HPMaxUp"],
                "projected_hp":projected.derived.hp
            }));
    }
}

// Script spelling, public projection key and native property. The same row
// drives authored additions, display labels and decomposition provenance.
const ADDITIVE_STATS: &[(&str, &str, &str)] = &[
    ("hp", "hp", "HPMaxAdd"),
    ("atk", "atk", "AtkAdd"),
    ("def", "def", "DefAdd"),
    ("hp%", "hp_percent", "HPMaxUp"),
    ("atk%", "atk_percent", "AtkUp"),
    ("def%", "def_percent", "DefUp"),
    ("cr%", "crit_rate", "CritBase"),
    ("cd%", "crit_damage_bonus", "CritDamageBase"),
    ("dmg%", "damage_bonus", "DamageUpGeneralBase"),
    ("anima%", "anima_bonus", "DamageUpNatureBase"),
    ("chaos%", "chaos_bonus", "DamageUpChaosBase"),
    ("cosmos%", "cosmos_bonus", "DamageUpCosmosBase"),
    (
        "incantation%",
        "incantation_bonus",
        "DamageUpIncantationBase",
    ),
    ("lakshana%", "lakshana_bonus", "DamageUpLakshanaBase"),
    ("psyche%", "psyche_bonus", "DamageUpPsycheBase"),
    ("heal%", "healing_bonus", "HealUp"),
    ("mental%", "mental_damage_bonus", "DamageUpPsychicallyBase"),
    ("shield%", "shield_bonus", "ShieldEfficiency"),
    ("ce%", "charge_efficiency", "ChargeGetEfficiencyBase"),
    ("ci", "cycle_intensity", "MagBase"),
    ("bi", "break_intensity", "UnbalIntensityBase"),
];

const MODIFIERS: &[(&str, &str)] = &[
    ("attack_dmg%", "attack_damage_bonus"),
    ("skill_dmg%", "skill_damage_bonus"),
    ("burst_dmg%", "burst_damage_bonus"),
    ("summon_dmg%", "summon_damage_bonus"),
    ("resist_pen%", "resistance_penetration"),
    ("anima_pen%", "anima_penetration"),
    ("chaos_pen%", "chaos_penetration"),
    ("cosmos_pen%", "cosmos_penetration"),
    ("incantation_pen%", "incantation_penetration"),
    ("lakshana_pen%", "lakshana_penetration"),
    ("psyche_pen%", "psyche_penetration"),
    ("mental_pen%", "mental_penetration"),
];

pub(crate) fn is_modifier(key: &str) -> bool {
    MODIFIERS.iter().any(|row| row.1 == key)
}

fn project_modifiers(
    additions: &BTreeMap<String, Ratio>,
    party_additions: &BTreeMap<String, Ratio>,
) -> Result<crate::simulation::CombatModifiers, String> {
    let sum = |key: &str, fallback: Option<&str>| {
        let value = |stats: &BTreeMap<String, Ratio>| {
            ExactFraction::from_ratio(
                stats
                    .get(key)
                    .or_else(|| fallback.and_then(|key| stats.get(key)))
                    .copied()
                    .unwrap_or(Ratio::zero()),
            )
        };
        ratio(value(additions)?.add(value(party_additions)?)?)
    };
    let modifiers = crate::simulation::CombatModifiers {
        attack_damage_bonus: sum("attack_damage_bonus", None)?,
        skill_damage_bonus: sum("skill_damage_bonus", None)?,
        burst_damage_bonus: sum("burst_damage_bonus", None)?,
        summon_damage_bonus: sum("summon_damage_bonus", None)?,
        resistance_penetration: sum("resistance_penetration", None)?,
        channel_penetration: [
            ("anima_penetration", "NATURE"),
            ("chaos_penetration", "CHAOS"),
            ("cosmos_penetration", "COSMOS"),
            ("incantation_penetration", "INCANTATION"),
            ("lakshana_penetration", "LAKSHANA"),
            ("psyche_penetration", "PSYCHE"),
            ("mental_penetration", "MENTAL"),
        ]
        .into_iter()
        .filter(|(key, _)| additions.contains_key(*key) || party_additions.contains_key(*key))
        .map(|(key, channel)| Ok((channel.into(), sum(key, Some("resistance_penetration"))?)))
        .collect::<Result<_, String>>()?,
    };
    modifiers.validate()?;
    Ok(modifiers)
}

pub(crate) fn stat_key(label: &str) -> Option<&'static str> {
    ADDITIVE_STATS
        .iter()
        .find(|row| row.0 == label)
        .map(|row| row.1)
        .or_else(|| MODIFIERS.iter().find(|row| row.0 == label).map(|row| row.1))
}

pub(crate) fn stat_label(key: &str) -> &str {
    ADDITIVE_STATS
        .iter()
        .find(|row| row.1 == key)
        .map(|row| row.0)
        .or_else(|| MODIFIERS.iter().find(|row| row.1 == key).map(|row| row.0))
        .unwrap_or(key)
}

pub(super) fn additive_property(name: &str) -> Result<&'static str, String> {
    ADDITIVE_STATS
        .iter()
        .find(|row| row.1 == name)
        .map(|row| row.2)
        .ok_or_else(|| format!("unsupported studio additive stat {name}"))
}

fn project_static_weapon_charge(
    tables: &BTreeMap<String, Value>,
    request: &Request,
    additives: &mut BTreeMap<String, Scalar>,
) -> Result<Option<Value>, String> {
    let good_boy_charge = crate::weapons::good_boy::projection::static_charge(
        tables,
        &request.content_id,
        request.weapon_id.as_deref(),
        request.refinement,
    )?;
    if let Some(weapon) = &good_boy_charge {
        let current = additives
            .get("ChargeGetEfficiencyBase")
            .copied()
            .map(native_fraction)
            .unwrap_or(ExactFraction::new(0, 1)?);
        additives.insert(
            "ChargeGetEfficiencyBase".into(),
            additive_scalar(current.add(ExactFraction::from_ratio(weapon.bonus)?)?)?,
        );
    }
    Ok(good_boy_charge.map(|weapon| weapon.report))
}

fn project_attributes(
    tables: &BTreeMap<String, Value>,
    request: &Request,
    additives: BTreeMap<String, Scalar>,
    puka: Option<u8>,
) -> Result<ntesim_data::stat_projection::Projection, String> {
    let mut overrides = BTreeMap::new();
    for (name, value) in [
        ("AtkBase", request.base_overrides.atk),
        ("HPMaxBase", request.base_overrides.hp),
        ("DefBase", request.base_overrides.def),
    ] {
        if let Some(value) = value {
            overrides.insert(name.into(), Scalar::from_parts(u128::from(value), 1)?);
        }
    }
    ntesim_data::stat_projection::project(
        tables,
        &ntesim_data::stat_projection::Request {
            character_id: request.character_id.clone(),
            level: request.level,
            max_level: request.max_level,
            weapon_id: request.weapon_id.clone(),
            weapon_level: request.weapon_level,
            weapon_max_level: request.weapon_max_level,
            refinement: request.refinement,
            set_id: request.set_id.clone(),
            set_count: request.set_count,
            base_overrides: overrides,
            puka,
            additive_attributes: additives,
        },
    )
}

pub fn project(tables: &BTreeMap<String, Value>, request: &Request) -> Result<Response, String> {
    project_for_party(tables, request, None, false, &BTreeMap::new())
}

pub(crate) fn project_for_party(
    tables: &BTreeMap<String, Value>,
    request: &Request,
    puka: Option<u8>,
    team_has_three_elements: bool,
    party_additions: &BTreeMap<String, Ratio>,
) -> Result<Response, String> {
    crate::registry::validate_awakening_selection(&request.character_id, &request.awakening)?;
    crate::weapons::mamen::validate_fons(
        request.weapon_id.as_deref().unwrap_or_default(),
        request.weapon_fons,
    )?;
    if request.content_id != "ntesim-current" {
        return Err(format!(
            "unsupported studio package identity: {}",
            request.content_id
        ));
    }
    let element = ntesim_data::character::definition(&request.character_id)?
        .element
        .native_key();
    element_attribute(element)?;
    let mut additives = BTreeMap::new();
    for (name, value) in request.additive_stats.iter().chain(party_additions) {
        if is_modifier(name) {
            continue;
        }
        let property = additive_property(name)?;
        let value = ExactFraction::from_ratio(*value)
            .and_then(native_scalar)
            .map_err(|error| {
                if name == "charge_efficiency" {
                    format!("invalid charge efficiency addition: {error}")
                } else {
                    error
                }
            })?;
        let previous = additives
            .get(property)
            .copied()
            .map(native_fraction)
            .unwrap_or_default();
        additives.insert(
            property.into(),
            native_scalar(previous.add(native_fraction(value))?)?,
        );
    }
    let owner_hp = crate::registry::static_hp(&request.character_id, &request.awakening);
    let edgar_hp_bonus = owner_hp.map_or_else(Ratio::zero, |owner| owner.bonus);
    if edgar_hp_bonus.numerator != 0 {
        let existing = additives
            .get("HPMaxUp")
            .copied()
            .map(native_fraction)
            .unwrap_or(ExactFraction::new(0, 1)?);
        additives.insert(
            "HPMaxUp".into(),
            additive_scalar(existing.add(ExactFraction::from_ratio(edgar_hp_bonus)?)?)?,
        );
    }
    let mut static_hp_evidence = None;
    if let Some(weapon_id) = request.weapon_id.as_deref()
        && let Some(contribution) = super::gear::project_static_hp(&StaticHpRequest {
            tables,
            schema_version: 1,
            content_id: &request.content_id,
            weapon_id,
            refinement: request.refinement,
            team_has_three_elements,
        })?
        && let Some(evidence) = contribution.studio
    {
        let hp_percent_before = additives
            .get("HPMaxUp")
            .copied()
            .map(native_fraction)
            .unwrap_or(ExactFraction::new(0, 1)?);
        let hp_percent_after = hp_percent_before.add(contribution.bonus)?;
        additives.insert("HPMaxUp".into(), additive_scalar(hp_percent_after)?);
        let receipt = json!({
            "weapon_id":request.weapon_id,
            "refinement":request.refinement,
            "native_parameter":contribution.parameter,
            "native_parameter_report":contribution.native_report,
            "hp_percent_before":exact_receipt(ratio(hp_percent_before)?)?,
            "hp_percent_after":exact_receipt(ratio(hp_percent_after)?)?,
            "settlement":evidence.settlement
        });
        static_hp_evidence = Some((evidence, receipt));
    }
    let static_hp_weapon = project_static_weapon_hp(tables, request, &mut additives)?;
    let good_boy_charge = project_static_weapon_charge(tables, request, &mut additives)?;
    let projected = project_attributes(tables, request, additives, puka)?;
    let attributes = &projected.attributes;
    let attribute = |name: &str| {
        attributes
            .get(name)
            .copied()
            .map(native_fraction)
            .ok_or_else(|| format!("required projected attribute missing: {name}"))
    };
    let optional = |name: &str| match attributes.get(name) {
        Some(value) => Ok(native_fraction(*value)),
        None => ExactFraction::new(0, 1),
    };
    if !optional("DamageUpNormalBase")?.is_zero() {
        return Err("unsupported studio typed bonus DamageUpNormalBase".into());
    }
    let base = BTreeMap::from([
        ("atk".into(), integral(attribute("AtkBase")?, "base ATK")?),
        ("hp".into(), integral(attribute("HPMaxBase")?, "base HP")?),
        ("def".into(), integral(attribute("DefBase")?, "base DEF")?),
    ]);
    let mut static_stats = super::stats::StaticReceipts::Studio {
        attributes,
        derived: &projected.derived,
        base: &base,
    }
    .project()?;
    static_stats.combat_modifiers = project_modifiers(&request.additive_stats, party_additions)?;
    let consumed = super::stats::STATIC_ATTRIBUTES;
    let mut unmodeled_attributes = BTreeMap::new();
    for (name, value) in attributes {
        if !consumed.contains(&name.as_str()) && value.numerator() != 0 {
            unmodeled_attributes.insert(name.clone(), value.receipt());
        }
    }
    let mut evidence = projected.evidence.clone();
    if let Some(weapon) = good_boy_charge {
        evidence.push(json!({"id":"good_boy_static_charge_projection","weapon":weapon}));
    }
    record_static_weapon_hp(&mut evidence, static_hp_weapon, &projected);
    if let Some((descriptor, receipt)) = static_hp_evidence {
        let weapon_evidence = json!({
            "id":descriptor.id,
            "native_base_hp":attributes["HPMaxBase"],
            "native_hp_percent":attributes["HPMaxUp"],
            "projected_hp":projected.derived.hp,
            "weapon":receipt,
        });
        evidence.push(weapon_evidence);
    }
    if let Some(owner_hp) = owner_hp {
        evidence.push(json!({
                "id":"edgar_a5_max_hp_projection",
                "awakening":request.awakening,
                "base_hp":base["hp"],
                "hp_percent_excluding_edgar_a5":exact_receipt(ratio(optional("HPMaxUp")?.sub(ExactFraction::from_ratio(edgar_hp_bonus)?)?)?)?,
                "hp_flat":exact_receipt(ratio(optional("HPMaxAdd")?)?)?,
                "edgar_a5_hp_percent":edgar_hp_bonus,
                "final_hp":static_stats.hp,
                "source":owner_hp.studio_source
            }));
    }
    let charge_efficiency = ratio(attribute("ChargeGetEfficiencyBase")?)?;
    let decomposition = super::decomposition::project(
        &projected,
        &request.additive_stats,
        party_additions,
        edgar_hp_bonus,
        consumed,
    )?;
    decomposition.validate_static_stats(&static_stats)?;
    crate::gear::validate_charge_multiplier(charge_efficiency)?;
    let native_action_metadata =
        native_action_metadata(&request.content_id, tables, &request.character_id)?;
    let mut public_actions =
        super::public_actions::project(&request.character_id, &native_action_metadata)?;
    if request
        .weapon_id
        .as_deref()
        .is_some_and(crate::gear::arc::supports)
    {
        public_actions.insert("arc".into(), super::public_actions::arc());
    }
    let equipment_projection =
        super::studio_equipment::describe(tables, request, charge_efficiency);
    Ok(Response {
        decomposition,
        static_stats,
        energy_capacity: match crate::registry::lookup_kit(&request.character_id)
            .and_then(|kit| kit.energy_capacity())
        {
            Some(capacity) => capacity,
            None => integral(attribute("ChargeMax")?, "energy capacity")?,
        },
        charge_efficiency,
        base,
        evidence: json!(evidence),
        unmodeled_attributes,
        native_action_metadata,
        public_actions,
        equipment_projection,
        stochastic_crit: super::public_actions::critical_policy(
            &request.character_id,
            request.slot,
        )?,
    })
}

#[cfg(test)]
mod tests;
