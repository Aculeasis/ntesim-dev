//! Build declarations delegate stat and passive derivation to the existing Rust projector.

use ntesim_core::formula::Ratio;
use std::collections::BTreeMap;

use super::{
    catalog::Catalog,
    configuration::failure,
    evaluate::{Bindings, Evaluator, Value},
    number::ExactNumber,
    validation::Diagnostic,
    *,
};
use crate::{
    build::{EquipmentProjection, studio_projection},
    simulation::GameActorConfig,
};

#[derive(Clone, Debug)]
pub struct CompiledActor {
    pub name: String,
    pub loc: SourceLocation,
    pub(super) crit_rate_loc: Option<SourceLocation>,
    pub weapon: Option<inspection::WeaponInspection>,
    pub actor: GameActorConfig,
    pub projection: studio_projection::Response,
    pub contributions: BTreeMap<String, Ratio>,
    pub set_count: u32,
}

#[derive(Default)]
pub(super) struct StatAdditions {
    totals: BTreeMap<String, (ExactNumber, SourceLocation)>,
    crit_rate_loc: Option<SourceLocation>,
}

impl StatAdditions {
    pub fn add(
        &mut self,
        pairs: &[Field],
        scope: &Bindings,
        evaluator: &mut Evaluator,
    ) -> Result<(), Diagnostic> {
        for field in pairs {
            let (key, expression) = (&field.key, &field.value);
            let fail = |message| failure(message, &expression.range);
            let native = studio_projection::stat_key(key)
                .ok_or_else(|| failure(format!("Unsupported combat stat '{key}'."), &field.loc))?;
            let value = evaluate(expression, scope, evaluator)?;
            let value = value.number().map_err(fail)?;
            if value < &ExactNumber::from(0) {
                return Err(fail("Stat contributions must be nonnegative.".into()));
            }
            // Repeated stat rows add up. A trailing zero does not change the rate.
            if native == "crit_rate" && !value.is_zero() {
                self.crit_rate_loc = Some(expression.range.clone());
            }
            let total = self
                .totals
                .entry(native.into())
                .or_insert_with(|| (ExactNumber::from(0), expression.range.clone()));
            total.0 = total.0.add(value).map_err(fail)?;
            if !value.is_zero() {
                total.1 = expression.range.clone();
            }
        }
        Ok(())
    }

    pub fn ratios(&self) -> Result<BTreeMap<String, Ratio>, Diagnostic> {
        self.totals
            .iter()
            .map(|(key, (value, loc))| {
                let (numerator, denominator) = value
                    .to_safe_ratio()
                    .map_err(|message| failure(message, loc))?;
                Ok((
                    key.clone(),
                    Ratio {
                        numerator,
                        denominator,
                    },
                ))
            })
            .collect()
    }
}

pub(super) struct ActorDraft {
    pub name: String,
    pub loc: SourceLocation,
    request: studio_projection::Request,
    talents: [u32; 3],
    qte_level: u32,
    gender: Option<crate::simulation::ZeroGender>,
    weapon_loc: Option<SourceLocation>,
    weapon_level_loc: Option<SourceLocation>,
    hp_loc: Option<SourceLocation>,
    energy_loc: Option<SourceLocation>,
    start_hp: Option<u64>,
    start_hp_ratio: Option<ExactNumber>,
    start_energy: Option<u64>,
    start_cycle: Option<u64>,
    technique: crate::characters::lacrimosa::gift::Technique,
    initial_resources: crate::simulation::GameInitialResources,
    stats: StatAdditions,
}

fn initial_resource(key: &str) -> bool {
    matches!(
        key,
        "start_grains"
            | "start_loans"
            | "start_malice"
            | "start_crime"
            | "start_power"
            | "start_moon"
            | "start_plot"
            | "start_bullets"
            | "start_resonance"
            | "start_karma"
            | "start_keys"
            | "start_skill_stocks"
            | "start_kindling"
            | "start_string_energy"
    )
}

pub(super) fn numeric_parameter(key: &str) -> bool {
    matches!(
        key,
        "start_hp" | "start_hp%" | "start_energy" | "start_cycle"
    ) || initial_resource(key)
}

fn integer(value: &Value) -> Result<u64, String> {
    value.number()?.to_safe_integer()
}

fn evaluate(
    expression: &Expression,
    scope: &Bindings,
    evaluator: &mut Evaluator,
) -> Result<Value, Diagnostic> {
    evaluator.evaluate(expression, scope).map_err(Into::into)
}

impl ActorDraft {
    pub fn new(
        declaration: &Declaration,
        slot: usize,
        catalog: &Catalog,
        scope: &Bindings,
        evaluator: &mut Evaluator,
    ) -> Result<Self, Diagnostic> {
        let fail = |message| failure(message, &declaration.loc);
        let DeclarationKind::Character {
            actor,
            level,
            awakening,
            talents,
            extra_fields,
            ..
        } = &declaration.kind
        else {
            return Err(fail("Expected a character declaration.".into()));
        };
        let level = level
            .as_ref()
            .ok_or_else(|| fail("char requires lvl=current/cap.".into()))?;
        let selection = match awakening
            .as_ref()
            .ok_or_else(|| fail("char requires awakening.".into()))?
        {
            AwakeningSelection::Rank(rank) if *rank <= 6 => {
                ntesim_data::AwakeningSelection::prefix(*rank)
            }
            AwakeningSelection::Explicit(indices) => {
                let indices = indices
                    .iter()
                    .map(|i| u8::try_from(*i).map_err(|_| "Invalid awakening index.".to_owned()))
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(fail)?;
                ntesim_data::AwakeningSelection::selected(indices).map_err(fail)?
            }
            _ => return Err(fail("Awakening rank must be in 0..6.".into())),
        };
        let talents = talents
            .as_ref()
            .ok_or_else(|| fail("char requires talent.".into()))?;
        let character_id = catalog.resolve("character", actor).map_err(fail)?;
        let breakthrough =
            ntesim_data::skill_levels::breakthrough(&character_id, level.current, Some(level.cap))
                .map_err(|message| failure(message, &level.loc))?;
        let abilities = crate::simulation::configured_abilities(&character_id).map_err(fail)?;
        // Validate even unused purchases while their source expressions are available.
        let mut purchased = [0; 4];
        for (index, label) in ["Normal", "Skill", "Ultimate", "QTE"]
            .into_iter()
            .enumerate()
        {
            let expression = match talents {
                TalentLevels::Shared(level) => level.as_ref(),
                TalentLevels::Individual(levels) => &levels[index],
            };
            let at_value = |message| failure(message, &expression.range);
            let level_value = if index > 0 && matches!(talents, TalentLevels::Shared(_)) {
                purchased[0]
            } else {
                let value = integer(&evaluate(expression, scope, evaluator)?).map_err(at_value)?;
                u32::try_from(value)
                    .map_err(|_| at_value(format!("{label} level exceeds its integer range.")))?
            };
            crate::build::skill_levels::effective_skill_array_index(
                ntesim_data::skill_levels::frozen::tables(),
                &character_id,
                abilities[index],
                level_value,
                breakthrough,
                &selection,
            )
            .map_err(|error| {
                at_value(format!(
                    "{actor}: invalid purchased {label} level {level_value} at {}/{}: {error}",
                    level.current, level.cap,
                ))
            })?;
            purchased[index] = level_value;
        }
        let [normal, skill, ultimate, qte_level] = purchased;
        let mut draft = Self {
            name: actor.clone(),
            loc: declaration.loc.clone(),
            talents: [normal, skill, ultimate],
            qte_level,
            gender: None,
            request: studio_projection::Request {
                slot,
                content_id: "ntesim-current".into(),
                character_id,
                level: level.current,
                max_level: Some(level.cap),
                awakening: selection,
                weapon_id: None,
                weapon_level: None,
                weapon_max_level: None,
                weapon_fons: None,
                refinement: 1,
                set_id: None,
                set_count: 0,
                base_overrides: Default::default(),
                additive_stats: BTreeMap::new(),
            },
            weapon_loc: None,
            weapon_level_loc: None,
            hp_loc: None,
            energy_loc: None,
            start_hp: None,
            start_hp_ratio: None,
            start_energy: None,
            start_cycle: None,
            technique: Default::default(),
            initial_resources: Default::default(),
            stats: StatAdditions::default(),
        };
        for field in extra_fields {
            let (key, expression) = (&field.key, &field.value);
            if key == "gender" {
                use crate::simulation::ZeroGender;
                if draft.request.character_id != "character:1046" {
                    return Err(failure(
                        "The gender parameter requires Zero.".into(),
                        &expression.range,
                    ));
                }
                let gender = match &expression.kind {
                    ExpressionKind::Identifier(name) | ExpressionKind::StringLiteral(name) => {
                        name.as_str()
                    }
                    _ => "",
                };
                draft.gender = Some(match gender {
                    "male" => ZeroGender::Male,
                    "female" => ZeroGender::Female,
                    _ => {
                        return Err(failure(
                            "Zero gender must be male or female.".into(),
                            &expression.range,
                        ));
                    }
                });
                continue;
            }
            if key == "technique" {
                draft.set_technique(expression)?;
                continue;
            }
            if !numeric_parameter(key) {
                return Err(failure(
                    format!("Unknown character parameter '{key}'."),
                    &field.loc,
                ));
            }
            if matches!(key.as_str(), "start_hp" | "start_hp%") {
                if draft.hp_loc.replace(expression.range.clone()).is_some() {
                    return Err(failure(
                        "start_hp and start_hp% are mutually exclusive.".into(),
                        &field.loc,
                    ));
                }
            } else if key == "start_energy" {
                draft.energy_loc = Some(expression.range.clone());
            }
            let value = evaluate(expression, scope, evaluator)?;
            let result = match key.as_str() {
                "start_hp" => integer(&value).map(|v| draft.start_hp = Some(v)),
                "start_energy"
                    if draft.request.character_id == crate::characters::hotori::CHARACTER_ID =>
                {
                    value.number().and_then(|v| {
                        let (numerator, denominator) = v.to_safe_ratio()?;
                        let exact = Ratio {
                            numerator,
                            denominator,
                        };
                        crate::characters::hotori::timepiece::initial_pool(Some(exact), 0)?;
                        draft.start_energy = Some(numerator / denominator);
                        draft.initial_resources.timepiece = (denominator != 1).then_some(exact);
                        Ok(())
                    })
                }
                "start_energy" => integer(&value).map(|v| draft.start_energy = Some(v)),
                key if initial_resource(key) => value.number().and_then(|v| {
                    let (numerator, denominator) = v.to_safe_ratio()?;
                    let initial = Some(Ratio {
                        numerator,
                        denominator,
                    });
                    match key {
                        "start_grains" => draft.initial_resources.grains = initial,
                        "start_loans" => draft.initial_resources.loans = initial,
                        "start_malice" => draft.initial_resources.malice = initial,
                        "start_crime" => draft.initial_resources.crime = initial,
                        "start_power" => draft.initial_resources.power = initial,
                        "start_moon" => draft.initial_resources.moon = initial,
                        "start_plot" => draft.initial_resources.plot = initial,
                        "start_bullets" => draft.initial_resources.bullets = initial,
                        "start_resonance" => draft.initial_resources.resonance = initial,
                        "start_karma" => draft.initial_resources.karma = initial,
                        "start_keys" => draft.initial_resources.keys = initial,
                        "start_skill_stocks" => draft.initial_resources.stocks = initial,
                        "start_kindling" => draft.initial_resources.kindling = initial,
                        "start_string_energy" => draft.initial_resources.string_energy = initial,
                        _ => unreachable!(),
                    }
                    crate::registry::validate_initial_resources(
                        &draft.request.character_id,
                        draft.request.level,
                        &draft.request.awakening,
                        &draft.initial_resources,
                    )
                }),
                "start_cycle" => integer(&value).and_then(|v| {
                    let capacity = crate::simulation::reactions::CYCLE_CAPACITY;
                    if v > capacity {
                        return Err(format!(
                            "start_cycle exceeds the nominal {capacity} Cycle capacity."
                        ));
                    }
                    draft.start_cycle = Some(v);
                    Ok(())
                }),
                "start_hp%" => value.number().and_then(|v| {
                    if v <= &ExactNumber::from(0) || v > &ExactNumber::from(1) {
                        return Err("start_hp% must be greater than 0 and at most 1.".into());
                    }
                    draft.start_hp_ratio = Some(v.clone());
                    Ok(())
                }),
                _ => unreachable!("checked numeric character parameter"),
            };
            result.map_err(|message| failure(message, &expression.range))?;
        }
        Ok(draft)
    }

    pub(super) fn set_technique(&mut self, expression: &Expression) -> Result<(), Diagnostic> {
        let fail = |message| failure(message, &expression.range);
        if self.request.character_id != "character:1004" {
            return Err(fail("The technique parameter requires Lacrimosa.".into()));
        }
        let name = match &expression.kind {
            ExpressionKind::Identifier(name) | ExpressionKind::StringLiteral(name) => name,
            _ => {
                return Err(fail(
                    "Lacrimosa technique requires a technique name.".into(),
                ));
            }
        };
        self.technique =
            crate::characters::lacrimosa::gift::Technique::parse(name).map_err(fail)?;
        Ok(())
    }

    pub fn equip(
        &mut self,
        declaration: &Declaration,
        catalog: &Catalog,
        scope: &Bindings,
        evaluator: &mut Evaluator,
    ) -> Result<(), Diagnostic> {
        let fail = |message| failure(message, &declaration.loc);
        match &declaration.kind {
            DeclarationKind::Weapon {
                weapon_id,
                id_loc,
                refinement,
                refinement_loc,
                level,
                extra_fields,
                ..
            } => {
                if self.request.weapon_id.is_some() {
                    return Err(fail("Duplicate weapon declaration.".into()));
                }
                let weapon = catalog
                    .resolve("weapon", weapon_id)
                    .map_err(|message| failure(message, id_loc))?;
                for field in extra_fields {
                    let (key, expression) = (&field.key, &field.value);
                    if key != "fons" || weapon != crate::weapons::mamen::WEAPON_ID {
                        return Err(failure(
                            format!("Unknown parameter '{key}' for weapon '{weapon}'."),
                            &field.loc,
                        ));
                    }
                    self.request.weapon_fons = Some(
                        integer(&evaluate(expression, scope, evaluator)?)
                            .map_err(|message| failure(message, &expression.range))?,
                    );
                }
                let refinement =
                    refinement.ok_or_else(|| fail("weapon requires refine.".into()))?;
                if !(1..=5).contains(&refinement) {
                    return Err(failure("refine must be in 1..5.".into(), refinement_loc));
                }
                self.weapon_loc = Some(id_loc.clone());
                self.weapon_level_loc = level.as_ref().map(|l| l.loc.clone());
                self.request.weapon_id = Some(weapon);
                self.request.refinement = refinement;
                let default = ntesim_data::stat_projection::DEFAULT_WEAPON_LEVEL;
                let (current, cap) = level
                    .as_ref()
                    .map_or((default, default), |l| (l.current, l.cap));
                self.request.weapon_level = Some(current);
                self.request.weapon_max_level = Some(cap);
            }
            DeclarationKind::Cartridge {
                cartridge_id,
                id_loc,
                count,
                count_loc,
                ..
            } => {
                if self.request.set_id.is_some() {
                    return Err(fail("Multiple cartridge sets are not supported.".into()));
                }
                if !(1..=4).contains(count) {
                    return Err(failure(
                        "cartridge count must be in 1..4.".into(),
                        count_loc,
                    ));
                }
                self.request.set_id = Some(
                    catalog
                        .resolve("cartridge", cartridge_id)
                        .map_err(|message| failure(message, id_loc))?,
                );
                self.request.set_count = *count;
            }
            _ => return Err(fail("Expected equipment declaration.".into())),
        }
        Ok(())
    }

    pub fn stats(
        &mut self,
        pairs: &[Field],
        scope: &Bindings,
        evaluator: &mut Evaluator,
    ) -> Result<(), Diagnostic> {
        self.stats.add(pairs, scope, evaluator)
    }

    pub fn character_id(&self) -> &str {
        &self.request.character_id
    }

    pub fn finish(
        mut self,
        tables: &BTreeMap<String, serde_json::Value>,
        puka: Option<u8>,
        team_has_three_elements: bool,
        party_stats: &StatAdditions,
    ) -> Result<CompiledActor, Diagnostic> {
        let fail = |message| failure(message, &self.loc);
        self.request.additive_stats = self.stats.ratios()?;
        let party_additions = party_stats.ratios()?;
        let mut projection = {
            #[cfg(feature = "performance-diagnostics")]
            let _span = crate::performance::Span::new("source.actor_projection");
            studio_projection::project_for_party(
                tables,
                &self.request,
                puka,
                team_has_three_elements,
                &party_additions,
            )
            .map_err(|message| {
                // Classify projection errors only on failure; keep non-equipment errors on the actor.
                if let (Some(id), Some(loc)) = (&self.request.weapon_id, &self.weapon_loc) {
                    if ntesim_data::equipment::weapon_group_binding(
                        tables,
                        &self.request.character_id,
                        id,
                    )
                    .is_err()
                    {
                        return failure(message, loc);
                    }
                    if let (Some(level), Some(cap), Some(loc)) = (
                        self.request.weapon_level,
                        self.request.weapon_max_level,
                        &self.weapon_level_loc,
                    ) && (level == 0
                        || level > cap
                        || ntesim_data::stat_projection::weapon_stage(tables, id, level, Some(cap))
                            .is_err())
                    {
                        return failure(message, loc);
                    }
                }
                fail(message)
            })?
        };
        if self.gender == Some(crate::simulation::ZeroGender::Female) {
            for action in projection.public_actions.values_mut() {
                crate::characters::zero::project_female(action);
            }
        }
        if let Some(skill) = projection.public_actions.get_mut("skill") {
            self.technique.project(skill);
        }
        let gear_procs = match &projection.equipment_projection {
            EquipmentProjection::Supported { gear_procs, .. } => gear_procs.clone(),
            EquipmentProjection::Unsupported { diagnostic } => {
                return Err(fail(diagnostic.clone()));
            }
        };
        let max_hp = projection.static_stats.hp;
        let hp = if let Some(ratio) = self.start_hp_ratio {
            ratio.floor_product(max_hp).map_err(fail)?
        } else {
            self.start_hp.unwrap_or(max_hp)
        };
        if hp == 0 || hp > max_hp {
            return Err(failure(
                "start_hp must be positive and at most maximum HP.".into(),
                self.hp_loc.as_ref().unwrap_or(&self.loc),
            ));
        }
        let energy = self.start_energy.unwrap_or(projection.energy_capacity);
        if energy > projection.energy_capacity {
            return Err(failure(
                "start_energy exceeds energy capacity.".into(),
                self.energy_loc.as_ref().unwrap_or(&self.loc),
            ));
        }
        let weapon = self
            .request
            .weapon_id
            .as_ref()
            .map(|id| inspection::WeaponInspection {
                id: id.clone(),
                level: self.request.weapon_level.expect("equipped weapon level"),
                max_level: self.request.weapon_max_level.expect("equipped weapon cap"),
                refinement: self.request.refinement,
                fons: self.request.weapon_fons,
            });
        let actor = GameActorConfig {
            slot: self.request.slot,
            character_id: self.request.character_id,
            character_level: self.request.level,
            awakening: self.request.awakening,
            purchased_skill_level: self.talents[1],
            gender: self.gender,
            purchased_qte_level: Some(self.qte_level),
            talent_levels: Some(self.talents),
            character_max_level: self.request.max_level,
            initial_hp: hp,
            initial_hp_max: max_hp,
            initial_energy: energy,
            energy_capacity: projection.energy_capacity,
            initial_cycle: self.start_cycle.unwrap_or(0),
            initial_resources: self.initial_resources,
            cycle_gain_efficiency: ntesim_core::formula::Ratio::one(),
            weapon_id: self.request.weapon_id.unwrap_or_default(),
            weapon_tier: self.request.refinement,
            set_id: self.request.set_id,
            static_stats: projection.static_stats.clone(),
            gear_procs,
        };
        Ok(CompiledActor {
            name: self.name,
            loc: self.loc,
            crit_rate_loc: self
                .stats
                .crit_rate_loc
                .into_iter()
                .chain(party_stats.crit_rate_loc.clone())
                .max_by_key(|loc| loc.offset),
            weapon,
            actor,
            projection,
            contributions: self.request.additive_stats,
            set_count: self.request.set_count,
        })
    }
}
