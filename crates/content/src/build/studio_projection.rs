//! The studio prepares declarations; this shared Rust path owns their stat math.
use super::*;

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
    additives: &mut BTreeMap<String, Value>,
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
            .map(receipt)
            .transpose()?
            .unwrap_or(ExactFraction::new(0, 1)?);
        let bonus = serde_json::from_value(weapon["hp_bonus"].clone())
            .map_err(|error| error.to_string())?;
        let hp_percent = previous.add(ExactFraction::from_ratio(bonus)?)?;
        additives.insert("HPMaxUp".into(), exact_receipt(ratio(hp_percent)?)?);
    }
    Ok(static_hp_weapon)
}

fn record_static_weapon_hp(
    evidence: &mut Value,
    static_hp_weapon: Option<Value>,
    attributes: &Value,
    projected: &Value,
) -> Result<(), String> {
    if let Some(weapon) = static_hp_weapon {
        evidence
            .as_array_mut()
            .ok_or("native stat evidence must be an array")?
            .push(json!({
                "id":"weapon_static_hp_projection", "weapon":weapon,
                "native_base_hp":attributes["HPMaxBase"],"native_hp_percent":attributes["HPMaxUp"],
                "projected_hp":projected["derived"]["hp_receipt"]
            }));
    }
    Ok(())
}

pub(super) fn additive_property(name: &str) -> Result<&'static str, String> {
    Ok(match name {
        "healing_bonus" => "HealUp",
        "mental_damage_bonus" => "DamageUpPsychicallyBase",
        "shield_bonus" => "ShieldEfficiency",
        "atk" => "AtkAdd",
        "hp" => "HPMaxAdd",
        "def" => "DefAdd",
        "crit_rate" => "CritBase",
        "crit_damage_bonus" => "CritDamageBase",
        "damage_bonus" => "DamageUpGeneralBase",
        "anima_bonus" => "DamageUpNatureBase",
        "chaos_bonus" => "DamageUpChaosBase",
        "cosmos_bonus" => "DamageUpCosmosBase",
        "incantation_bonus" => "DamageUpIncantationBase",
        "lakshana_bonus" => "DamageUpLakshanaBase",
        "psyche_bonus" => "DamageUpPsycheBase",
        "atk_percent" => "AtkUp",
        "hp_percent" => "HPMaxUp",
        "def_percent" => "DefUp",
        "charge_efficiency" => "ChargeGetEfficiencyBase",
        "cycle_intensity" => "MagBase",
        "break_intensity" => "UnbalIntensityBase",
        _ => return Err(format!("unsupported studio additive stat {name}")),
    })
}

fn project_static_weapon_charge(
    tables: &BTreeMap<String, Value>,
    request: &Request,
    additives: &mut BTreeMap<String, Value>,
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
            .map(receipt)
            .transpose()?
            .unwrap_or(ExactFraction::new(0, 1)?);
        let bonus: Ratio = serde_json::from_value(weapon["charge_efficiency_bonus"].clone())
            .map_err(|e| e.to_string())?;
        additives.insert(
            "ChargeGetEfficiencyBase".into(),
            exact_receipt(ratio(current.add(ExactFraction::from_ratio(bonus)?)?)?)?,
        );
    }
    Ok(good_boy_charge)
}

fn project_attributes(
    tables: &BTreeMap<String, Value>,
    request: &Request,
    additives: BTreeMap<String, Value>,
) -> Result<Value, String> {
    let mut overrides = BTreeMap::new();
    for (name, value) in [
        ("AtkBase", request.base_overrides.atk),
        ("HPMaxBase", request.base_overrides.hp),
        ("DefBase", request.base_overrides.def),
    ] {
        if let Some(value) = value {
            overrides.insert(
                name.into(),
                json!({"numerator":value.to_string(),"denominator":"1"}),
            );
        }
    }
    ntesim_data::stat_projection::compile(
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
            additive_attributes: additives,
        },
    )
}

pub fn project(tables: &BTreeMap<String, Value>, request: &Request) -> Result<Response, String> {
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
    for (name, value) in &request.additive_stats {
        let property = additive_property(name)?;
        let value = exact_receipt(*value).map_err(|error| {
            if name == "charge_efficiency" {
                format!("invalid charge efficiency addition: {error}")
            } else {
                error
            }
        })?;
        additives.insert(property.into(), value);
    }
    let owner_hp = crate::registry::static_hp(&request.character_id, &request.awakening);
    let edgar_hp_bonus = owner_hp.map_or_else(Ratio::zero, |owner| owner.bonus);
    if edgar_hp_bonus.numerator != 0 {
        let existing = additives
            .get("HPMaxUp")
            .map(receipt)
            .transpose()?
            .unwrap_or(ExactFraction::new(0, 1)?);
        additives.insert(
            "HPMaxUp".into(),
            exact_receipt(ratio(
                existing.add(ExactFraction::from_ratio(edgar_hp_bonus)?)?,
            )?)?,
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
            party: None,
        })?
        && let Some(evidence) = contribution.studio
    {
        let hp_percent_before = additives
            .get("HPMaxUp")
            .map(receipt)
            .transpose()?
            .unwrap_or(ExactFraction::new(0, 1)?);
        let hp_percent_after = hp_percent_before.add(contribution.bonus)?;
        additives.insert("HPMaxUp".into(), exact_receipt(ratio(hp_percent_after)?)?);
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
    let projected = project_attributes(tables, request, additives)?;
    let attributes = &projected["attributes"];
    let attribute = |name: &str| receipt(&attributes[name]);
    let optional = |name: &str| match attributes.get(name) {
        Some(value) => receipt(value),
        None => ExactFraction::new(0, 1),
    };
    if !optional("DamageUpNormalBase")?.is_zero() {
        return Err("unsupported studio typed bonus DamageUpNormalBase".into());
    }
    let base = BTreeMap::from([
        ("atk".into(), integer(&attributes["AtkBase"], "base ATK")?),
        ("hp".into(), integer(&attributes["HPMaxBase"], "base HP")?),
        ("def".into(), integer(&attributes["DefBase"], "base DEF")?),
    ]);
    let static_stats = GameActorStaticStats {
        base_atk: base["atk"],
        atk: ratio(receipt(&projected["derived"]["atk_receipt"])?)?,
        hp: nearest_integer(&projected["derived"]["hp_receipt"], "HP")?,
        base_hp: Some(base["hp"]),
        hp_percent: ratio(optional("HPMaxUp")?)?,
        hp_flat: ratio(optional("HPMaxAdd")?)?,
        def: nearest_integer(&projected["derived"]["def_receipt"], "DEF")?,
        base_def: Some(base["def"]),
        def_percent: ratio(optional("DefUp")?)?,
        def_flat: ratio(optional("DefAdd")?)?,
        crit_rate: ratio(attribute("CritBase")?)?,
        crit_damage_bonus: ratio(attribute("CritDamageBase")?)?,
        mental_damage_bonus: ratio(optional("DamageUpPsychicallyBase")?)?,
        healing_bonus: ratio(optional("HealUp")?)?,
        shield_bonus: ratio(optional("ShieldEfficiency")?)?,
        break_intensity: ratio(attribute("UnbalIntensityBase")?)?,
        cycle_intensity: ratio(optional("MagBase")?)?,
        break_efficiency_multiplier: ratio(attribute("UnbalAccrueEfficiencyBase")?)?,
        damage_bonus: ratio(optional("DamageUpGeneralBase")?)?,
        elemental_bonuses: super::stats::ELEMENT_ATTRIBUTES
            .iter()
            .map(|(element, property)| Ok(((*element).into(), ratio(optional(property)?)?)))
            .collect::<Result<_, String>>()?,
        elemental_bonus: Ratio::zero(),
    };
    let consumed = super::stats::STATIC_ATTRIBUTES;
    let mut unmodeled_attributes = BTreeMap::new();
    for (name, value) in attributes
        .as_object()
        .ok_or("projected attributes missing")?
    {
        if !consumed.contains(&name.as_str()) && !receipt(value)?.is_zero() {
            unmodeled_attributes.insert(name.clone(), value.clone());
        }
    }
    let mut evidence = projected["evidence"].clone();
    if let Some(weapon) = good_boy_charge {
        evidence
            .as_array_mut()
            .ok_or("native stat evidence must be an array")?
            .push(json!({"id":"good_boy_static_charge_projection","weapon":weapon}));
    }
    record_static_weapon_hp(&mut evidence, static_hp_weapon, attributes, &projected)?;
    if let Some((descriptor, receipt)) = static_hp_evidence {
        let weapon_evidence = json!({
            "id":descriptor.id,
            "native_base_hp":attributes["HPMaxBase"],
            "native_hp_percent":attributes["HPMaxUp"],
            "projected_hp":projected["derived"]["hp_receipt"],
            "weapon":receipt,
        });
        if let Some(items) = evidence.as_array_mut() {
            items.push(weapon_evidence);
        } else {
            return Err("native stat evidence must be an array".into());
        }
    }
    if let Some(owner_hp) = owner_hp {
        if let Some(items) = evidence.as_array_mut() {
            items.push(json!({
                "id":"edgar_a5_max_hp_projection",
                "awakening":request.awakening,
                "base_hp":base["hp"],
                "hp_percent_excluding_edgar_a5":exact_receipt(ratio(optional("HPMaxUp")?.sub(ExactFraction::from_ratio(edgar_hp_bonus)?)?)?)?,
                "hp_flat":exact_receipt(ratio(optional("HPMaxAdd")?)?)?,
                "edgar_a5_hp_percent":edgar_hp_bonus,
                "final_hp":static_stats.hp,
                "source":owner_hp.studio_source
            }));
        } else {
            return Err("native stat evidence must be an array".into());
        }
    }
    let charge_efficiency = ratio(attribute("ChargeGetEfficiencyBase")?)?;
    let decomposition = super::decomposition::project(
        &projected,
        &request.additive_stats,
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
            None => integer(&attributes["ChargeMax"], "energy capacity")?,
        },
        charge_efficiency,
        base,
        evidence,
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
