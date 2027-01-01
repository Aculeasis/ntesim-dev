//! Exact, causal views of settled native receipts. No combat rules are inferred.
use super::{
    ExactFraction, GameHpStatCause, GameHpStatRecipient, GameScenarioReport, GameStructuralHpChange,
};
use crate::characters::packet_semantics::BLOOD_DAMAGE_TAG;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, VecDeque};

/// Absolute combat time. The shared timeline closes its final bucket.
pub const FIRST_BUCKET_US: u64 = 1_000_000;
pub const MAX_DAMAGE_BINS: u64 = 240;

/// Whole grants left for a clock-backed account after explicit grants such as
/// Charge. Subtract from the reconciled ledger so fractional recovery and
/// overflow are rounded only once across the trial.
pub fn energy_source_remainder(
    granted: u64,
    overflow: u64,
    observed: (f64, f64, f64),
) -> Result<(f64, f64, f64), String> {
    let gross = granted as f64 - observed.0;
    let retained = granted as f64 - overflow as f64 - observed.1;
    let excess = overflow as f64 - observed.2;
    if gross < 0. || retained < 0. || excess < 0. || gross != retained + excess {
        return Err("Energy source trace exceeds the account ledger.".into());
    }
    Ok((gross, retained, excess))
}

pub fn damage_bucket_us(elapsed_us: u64) -> Result<u64, String> {
    let mut width = FIRST_BUCKET_US;
    while elapsed_us.div_ceil(width) > MAX_DAMAGE_BINS {
        width = width
            .checked_mul(2)
            .ok_or("absolute timeline bucket overflow")?;
    }
    Ok(width)
}

/// Keep hits exactly on a boundary in their own slot until the longest
/// trial is known. A trial ending at 10 s may still share a grid with 11 s.
pub fn damage_bin_count(elapsed_us: u64, bucket_us: u64) -> usize {
    (elapsed_us / bucket_us) as usize + 1
}

/// Merge adjacent buckets without rounding or dropping an odd final bin.
pub fn merge_damage_bins(bins: &mut Vec<u128>) -> Result<(), String> {
    merge_damage_columns(bins, 1)
}

/// Time-major layout. Merge each trial with its own next time bin.
pub(super) fn merge_damage_columns(bins: &mut Vec<u128>, width: usize) -> Result<(), String> {
    let count = (bins.len() / width).div_ceil(2);
    for row in 0..count {
        for column in 0..width {
            let from = 2 * row * width + column;
            bins[row * width + column] = bins[from]
                .checked_add(bins.get(from + width).copied().unwrap_or(0))
                .ok_or("rounded observation overflow")?;
        }
    }
    bins.truncate(count * width);
    Ok(())
}

/// Fold into the running total in delivery order, including redirected shares.
pub fn accumulate_shield_absorption(
    initial: f64,
    deliveries: &[super::GameActorDamageReceipt],
) -> f64 {
    deliveries.iter().fold(initial, |total, delivery| {
        total
            + delivery
                .absorbed_by_shields
                .iter()
                .map(|shield| shield.amount as f64)
                .sum::<f64>()
            + accumulate_shield_absorption(0., &delivery.redirected)
    })
}

impl GameScenarioReport {
    /// Callers assess eligibility before projecting a total or contribution.
    pub fn relative_damage_rate(&self, damage: ExactFraction) -> Result<ExactFraction, String> {
        damage.mul(ExactFraction::new(
            1_000_000,
            self.relative_elapsed_us.into(),
        )?)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DamageTotals {
    pub hits: usize,
    pub exact: ExactFraction,
    pub applied_hp_loss: u128,
    pub overkill: u128,
    /// Available only under the report's assessed completion/quality policy.
    pub dps: Option<ExactFraction>,
}

impl DamageTotals {
    fn empty() -> Result<Self, String> {
        Ok(Self {
            hits: 0,
            exact: ExactFraction::new(0, 1)?,
            applied_hp_loss: 0,
            overkill: 0,
            dps: None,
        })
    }

    fn add(&mut self, hit: &super::GameHitReceipt) -> Result<(), String> {
        let overkill = hit
            .rounded_damage
            .checked_sub(hit.applied_hp_loss)
            .ok_or("applied HP loss exceeds rounded damage")?;
        self.hits = self
            .hits
            .checked_add(1)
            .ok_or("damage hit count overflow")?;
        self.exact = ExactFraction::new(
            self.exact
                .numerator
                .checked_add(u128::from(hit.rounded_damage))
                .ok_or("rounded damage overflow")?,
            1,
        )?;
        self.applied_hp_loss = self
            .applied_hp_loss
            .checked_add(hit.applied_hp_loss.into())
            .ok_or("HP loss overflow")?;
        self.overkill = self
            .overkill
            .checked_add(overkill.into())
            .ok_or("overkill overflow")?;
        Ok(())
    }

    fn assess_dps(&mut self, report: &GameScenarioReport) -> Result<(), String> {
        if report.game_dps_computed
            && report.success
            && report.execution_completed
            && report.invariants_passed
            && report.relative_elapsed_us > 0
        {
            self.dps = Some(report.relative_damage_rate(self.exact)?);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DamageContribution {
    pub actor_index: usize,
    pub target_index: usize,
    pub ability_id: String,
    pub damage_effect_id: String,
    pub on_field: bool,
    pub totals: DamageTotals,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DamageAnalysis {
    pub total: DamageTotals,
    /// Stable actor/target/ability/effect/field ordering, independent of hash maps.
    pub contributions: Vec<DamageContribution>,
}

struct TargetHp<'a> {
    current: u64,
    maximum: u64,
    changes: VecDeque<&'a GameStructuralHpChange>,
    blood_hit: Option<(u64, usize)>,
}

impl TargetHp<'_> {
    fn apply_changes(&mut self, before_hit: Option<u64>) -> Result<(), String> {
        while let Some(change) = self.changes.front() {
            // At a shared timestamp the pre-change HP identifies earlier hits.
            if let Some(time) = before_hit
                && (change.time_us > time
                    || (change.time_us == time && change.hp_before != self.current))
            {
                break;
            }
            if change.hp_before != self.current || change.max_hp_before != self.maximum {
                return Err("target structural HP change differs from the current pool".into());
            }
            if change.cause == GameHpStatCause::Nightmare
                && self.blood_hit != Some((change.time_us, change.source_actor_index))
            {
                return Err("Nightmare HP change has no matching Blood hit".into());
            }
            self.blood_hit = None;
            self.current = change.hp_after;
            self.maximum = change.max_hp_after;
            self.changes.pop_front();
        }
        Ok(())
    }
}

impl GameScenarioReport {
    fn target_hp_ledger(&self) -> Result<Vec<TargetHp<'_>>, String> {
        let initial = self
            .state_timeline
            .first()
            .ok_or("missing initial state frame")?
            .targets
            .as_slice();
        if initial.len() != self.final_target_states.len()
            || initial
                .iter()
                .zip(&self.final_target_states)
                .enumerate()
                .any(|(i, (first, last))| first.target_index != i || last.target_index != i)
        {
            return Err("target identities differ from the initial HP ledger".into());
        }
        let mut hp = initial
            .iter()
            .map(|t| TargetHp {
                current: t.hp_current,
                maximum: t.hp_max,
                changes: VecDeque::new(),
                blood_hit: None,
            })
            .collect::<Vec<_>>();
        let mut last_change = 0;
        for change in &self.structural_hp_changes {
            let GameHpStatRecipient::Target(index) = change.recipient else {
                continue;
            };
            if change.time_us < last_change
                || change.time_us > self.absolute_elapsed_us
                || change.source_actor_index >= self.final_actor_states.len()
                || change.max_hp_before == 0
                || change.max_hp_after == 0
                || change.hp_before > change.max_hp_before
                || change.hp_after
                    != change.cause.target_hp(
                        change.hp_before,
                        change.max_hp_before,
                        change.max_hp_after,
                    )?
            {
                return Err("invalid target structural HP change".into());
            }
            last_change = change.time_us;
            hp.get_mut(index)
                .ok_or("structural HP target identity is invalid")?
                .changes
                .push_back(change);
        }
        Ok(hp)
    }

    pub fn damage_analysis(&self) -> Result<DamageAnalysis, String> {
        self.validate_clocks()?;
        self.validate_damage_parentage()?;
        let mut total = DamageTotals::empty()?;
        let mut groups: BTreeMap<(usize, usize, &str, &str, bool), DamageTotals> = BTreeMap::new();
        let mut hp = self.target_hp_ledger()?;
        let mut last_hit = 0;
        for hit in &self.hit_receipts {
            if hit.time_us < last_hit || hit.time_us > self.absolute_elapsed_us {
                return Err("invalid damage receipt time or delivery order".into());
            }
            last_hit = hit.time_us;
            if hit.damage.round_u64()? != hit.rounded_damage {
                return Err("damage receipt rounding differs from exact damage".into());
            }
            if hit.actor_index >= self.final_actor_states.len()
                || hit.active_actor_index >= self.final_actor_states.len()
            {
                return Err("damage receipt actor identity is invalid".into());
            }
            let remaining = hp
                .get_mut(hit.target_index)
                .ok_or("damage target identity is invalid")?;
            remaining.apply_changes(Some(hit.time_us))?;
            if hit.applied_hp_loss != remaining.current.min(hit.rounded_damage) {
                return Err("damage receipts do not reconcile applied target HP loss".into());
            }
            remaining.current -= hit.applied_hp_loss;
            total.add(hit)?;
            let metadata = self
                .hit_metadata(hit)
                .ok_or("invalid damage source metadata")?;
            remaining.blood_hit = (!remaining.changes.is_empty()
                && hit.applied_hp_loss > 0
                && metadata.packet.semantic_tags.contains(BLOOD_DAMAGE_TAG))
            .then_some((hit.time_us, hit.actor_index));
            let key = (
                hit.actor_index,
                hit.target_index,
                metadata.action.ability_id.as_str(),
                metadata.packet.damage_effect_id.as_str(),
                hit.actor_index == hit.active_actor_index,
            );
            groups
                .entry(key)
                .or_insert(DamageTotals::empty()?)
                .add(hit)?;
        }
        for target in &mut hp {
            target.apply_changes(None)?;
        }
        if total.exact != self.total_damage_exact
            || total.hits != self.hits_settled
            || hp
                .iter()
                .zip(&self.final_target_states)
                .any(|(hp, t)| hp.current != t.hp_current || hp.maximum != t.hp_max)
        {
            return Err("damage contributions differ from native totals/targets".into());
        }
        total.assess_dps(self)?;
        let contributions = groups
            .into_iter()
            .map(
                |(
                    (actor_index, target_index, ability_id, damage_effect_id, on_field),
                    mut totals,
                )| {
                    totals.assess_dps(self)?;
                    Ok(DamageContribution {
                        actor_index,
                        target_index,
                        ability_id: ability_id.to_owned(),
                        damage_effect_id: damage_effect_id.to_owned(),
                        on_field,
                        totals,
                    })
                },
            )
            .collect::<Result<Vec<_>, String>>()?;
        Ok(DamageAnalysis {
            total,
            contributions,
        })
    }
}
