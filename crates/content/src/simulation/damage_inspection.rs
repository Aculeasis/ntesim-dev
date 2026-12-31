//! Optional evidence for a single replay. Keep the report and batch formats unchanged.
use super::{ExactFraction, SourceScenarioReport};
use ntesim_core::combat::exact::{ExactDirectDamageBreakdown, ExactDirectDamageRequest};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct DamageInspection {
    pub seed: u64,
    pub combat_setup_sha256: String,
    pub engine_source_sha256: String,
    pub absolute_elapsed_us: u64,
    pub relative_elapsed_us: u64,
    pub total_damage_exact: ExactFraction,
    pub hits: Vec<InspectedHit>,
}

#[derive(Debug, Serialize)]
pub struct InspectedHit {
    pub time_us: u64,
    pub actor_index: usize,
    pub target_index: usize,
    pub metadata_id: usize,
    pub command_index: Option<usize>,
    pub autonomous_event_index: Option<usize>,
    pub critical: bool,
    pub damage: ExactFraction,
    pub rounded_damage: u64,
    pub calculation: Option<Box<DamageCalculation>>,
}

#[derive(Debug, Serialize)]
pub struct DamageCalculation {
    pub stat: ExactFraction,
    pub replacement_base: bool,
    pub ratio: ExactFraction,
    pub bonus: Option<DamageBonus>,
    pub crit_factor: ExactFraction,
    pub defense_factor: Option<ExactFraction>,
    pub defense_ignore: ExactFraction,
    pub target_defense: ExactFraction,
    pub resistance_factor: Option<ExactFraction>,
    pub target_resistance: ExactFraction,
    pub resistance_reduction: ExactFraction,
    pub final_multiplier: ExactFraction,
    pub special_multiplier: ExactFraction,
}

/// Additions to the general, elemental and mental components already on the receipt.
#[derive(Debug, Serialize)]
pub struct DamageBonus {
    pub total: ExactFraction,
    pub authored: ExactFraction,
    pub team: ExactFraction,
    pub character: ExactFraction,
    pub equipment: ExactFraction,
    pub reaction: ExactFraction,
    pub buffs: ExactFraction,
}

impl DamageCalculation {
    pub(super) fn capture(
        inputs: &ExactDirectDamageRequest,
        result: &ExactDirectDamageBreakdown,
        replacement_base: bool,
        [
            base,
            authored,
            before_team,
            before_owner,
            before_gear,
            after_gear,
            before_buffs,
        ]: [ExactFraction; 7],
    ) -> Result<Self, String> {
        let standard = inputs.kind.uses_standard_modifiers();
        let one = ExactFraction::new(1, 1)?;
        let bonus = if standard {
            Some(DamageBonus {
                total: inputs.damage_bonus,
                authored,
                team: before_owner.sub(before_team)?,
                character: before_gear.sub(before_owner)?,
                equipment: after_gear.sub(before_gear)?,
                reaction: before_buffs.sub(after_gear)?,
                buffs: before_team
                    .sub(base)?
                    .sub(authored)?
                    .add(inputs.damage_bonus.sub(before_buffs)?)?,
            })
        } else {
            None
        };
        Ok(Self {
            stat: inputs.stat,
            replacement_base,
            ratio: inputs.ratio,
            bonus,
            crit_factor: if result.crit_eligible {
                one.add(inputs.crit_bonus)?
            } else {
                one
            },
            defense_factor: inputs.kind.uses_defense().then_some(result.defense_factor),
            defense_ignore: inputs.defense_ignore,
            target_defense: inputs.target_defense,
            resistance_factor: standard.then_some(result.resistance_factor),
            target_resistance: inputs.target_resistance,
            resistance_reduction: inputs.resistance_reduction,
            final_multiplier: if standard {
                inputs.final_multiplier
            } else {
                one
            },
            special_multiplier: inputs.special_multiplier,
        })
    }
}

impl DamageInspection {
    pub(super) fn from_sample(
        sample: SourceScenarioReport,
        mut calculations: Vec<Option<Box<DamageCalculation>>>,
    ) -> Result<Self, String> {
        let report = sample.report;
        if sample.diagnostic.is_some()
            || !report.success
            || !report.execution_completed
            || !report.invariants_passed
            || report.halt_diagnostic.is_some()
            || calculations.len() > report.hit_receipts.len()
        {
            return Err("Damage inspection requires a completed sample.".into());
        }
        calculations.resize_with(report.hit_receipts.len(), || None);
        let mut hits = Vec::with_capacity(report.hit_receipts.len());
        for (hit, mut calculation) in report.hit_receipts.into_iter().zip(calculations) {
            if !hit.critical
                && let Some(direct) = &mut calculation
            {
                direct.crit_factor = ExactFraction::new(1, 1)?;
            }
            hits.push(InspectedHit {
                time_us: hit.time_us,
                actor_index: hit.actor_index,
                target_index: hit.target_index,
                metadata_id: hit.metadata_id,
                command_index: hit.command_index,
                autonomous_event_index: hit.autonomous_event_index,
                critical: hit.critical,
                damage: hit.damage,
                rounded_damage: hit.rounded_damage,
                calculation,
            });
        }
        Ok(Self {
            seed: report.seed,
            combat_setup_sha256: report.combat_setup_sha256,
            engine_source_sha256: report.engine_source_sha256,
            absolute_elapsed_us: report.absolute_elapsed_us,
            relative_elapsed_us: report.relative_elapsed_us,
            total_damage_exact: report.total_damage_exact,
            hits,
        })
    }
}
