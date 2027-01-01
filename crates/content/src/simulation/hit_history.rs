use super::{
    ExactFraction, GameBreakContribution, GameControlApplication, GameHitReceipt, GameSwitchOrigin,
    NativeScalingStat, metadata::ActionPacketMetadata,
};
use crate::{formula::Ratio, rng::Sample};

/// State read by later combat events and the batch accumulator.
#[derive(Clone)]
pub(crate) struct SettledHit {
    pub parent_hit_index: Option<usize>,
    pub autonomous_event_index: Option<usize>,
    pub switch_origin: Option<GameSwitchOrigin>,
    pub command_index: Option<usize>,
    pub time_us: u64,
    pub actor_index: usize,
    pub target_index: usize,
    pub metadata_id: usize,
    pub rounded_damage: u64,
    pub applied_hp_loss: u64,
}

impl SettledHit {
    pub(super) fn parentage(&self) -> super::model::HitParentage<'_> {
        super::model::HitParentage {
            parent_hit_index: self.parent_hit_index,
            time_us: self.time_us,
            actor_index: self.actor_index,
            target_index: self.target_index,
            command_index: self.command_index,
            autonomous_event_index: self.autonomous_event_index,
            switch_origin: &self.switch_origin,
        }
    }
}

/// A callback for the current packet can borrow its identifiers from delivery.
pub(crate) struct ConnectedHit<'a> {
    pub hit: &'a SettledHit,
    pub companion_damage: &'a [u64],
    pub damage_effect_id: &'a str,
    pub energy_group_id: Option<&'a str>,
}

pub(super) struct HitDetails {
    pub active_actor_index: usize,
    pub cast_instance: Option<u64>,
    pub damage_base_override: Option<ExactFraction>,
    pub control_applications: Vec<GameControlApplication>,
    pub break_contribution: Option<GameBreakContribution>,
    pub scaling_stat: NativeScalingStat,
    pub scaling_rate: Ratio,
    pub static_general_damage_bonus: ExactFraction,
    pub static_element_damage_bonus: ExactFraction,
    pub static_mental_damage_bonus: ExactFraction,
    pub non_crit_damage: ExactFraction,
    pub crit_damage: ExactFraction,
    pub crit_rate: Ratio,
    pub critical: bool,
    pub damage: ExactFraction,
    pub crit_sample: Option<Sample>,
}

/// How a hit varies across simultaneous compact trials. Only the current
/// event needs this information. Full reports and single trials skip it.
pub(super) enum DamageRoll {
    Fixed,
    Variants {
        damage: Vec<[u64; 2]>,
        draw: VariantDraw,
        overcap: bool,
    },
    Actor {
        rate: Ratio,
        damage: [u64; 2],
    },
    Scorch {
        damage: [u64; 2],
    },
    ScaledParent {
        factor: ExactFraction,
        parent_damage: u64,
    },
    Pending(Vec<ExactFraction>),
}

pub(super) enum VariantDraw {
    Fixed(bool),
    Actor(Ratio),
    Scorch,
}

impl DamageRoll {
    pub(super) fn alternatives(normal: ExactFraction, critical: ExactFraction) -> Option<[u64; 2]> {
        // Both exact contact and rounded HP loss can drive callbacks.
        if normal.is_zero() != critical.is_zero() {
            return None;
        }
        let amounts = [normal.round_u64().ok()?, critical.round_u64().ok()?];
        ((amounts[0] == 0) == (amounts[1] == 0)).then_some(amounts)
    }
}

#[derive(Default)]
pub(crate) struct HitHistory {
    pub(super) crit_overcap: Vec<super::CritOvercap>,
    pub(super) calculations: Option<Vec<Option<Box<super::DamageCalculation>>>>,
    settled: Vec<SettledHit>,
    receipts: Option<Vec<GameHitReceipt>>,
    pub(super) group: Option<Box<super::runtime::TrialGroup>>,
}

impl HitHistory {
    pub(super) fn for_forecast(&self) -> Self {
        Self {
            settled: self.settled.clone(),
            ..Default::default()
        }
    }

    pub(super) fn new(record_detail: bool) -> Self {
        Self {
            crit_overcap: Vec::new(),
            settled: Vec::new(),
            receipts: record_detail.then(Vec::new),
            calculations: None,
            group: None,
        }
    }

    pub(super) fn push(
        &mut self,
        hit: SettledHit,
        metadata: &ActionPacketMetadata,
        roll: impl FnOnce() -> Option<DamageRoll>,
        detail: impl FnOnce() -> HitDetails,
    ) {
        if let Some(receipts) = &mut self.receipts {
            let mut receipt = detail().into_receipt(&hit, metadata);
            if let Some(parent) = hit.parent_hit_index {
                receipt.cast_instance = receipts[parent].cast_instance;
            }
            receipts.push(receipt);
        }
        if let Some(group) = &mut self.group
            && roll().and_then(|rule| group.settle(&hit, rule)).is_none()
        {
            self.group = None;
        }
        self.settled.push(hit);
    }

    pub(super) fn batch_parts(
        &mut self,
    ) -> (&[SettledHit], &mut Option<Box<super::runtime::TrialGroup>>) {
        (&self.settled, &mut self.group)
    }

    pub(crate) fn companion_damage(&self) -> &[u64] {
        self.group.as_ref().map_or(&[], |group| group.last_damage())
    }

    pub(super) fn receipt_mut(&mut self, index: usize) -> Option<&mut GameHitReceipt> {
        self.receipts.as_mut().map(|receipts| &mut receipts[index])
    }

    pub(super) fn into_receipts(self) -> Vec<GameHitReceipt> {
        self.receipts.expect("full report requires detailed hits")
    }

    pub(super) fn receipts(&self) -> &[GameHitReceipt] {
        self.receipts
            .as_deref()
            .expect("full report requires detailed hits")
    }
}

impl HitDetails {
    fn into_receipt(self, hit: &SettledHit, metadata: &ActionPacketMetadata) -> GameHitReceipt {
        let detail = self;
        GameHitReceipt {
            active_actor_index: detail.active_actor_index,
            cast_instance: detail.cast_instance,
            parent_hit_index: hit.parent_hit_index,
            damage_base_override: detail.damage_base_override,
            autonomous_event_index: hit.autonomous_event_index,
            control_applications: detail.control_applications,
            switch_origin: hit.switch_origin.clone(),
            break_contribution: detail.break_contribution.map(Box::new),
            command_index: hit.command_index,
            time_us: hit.time_us,
            actor_index: hit.actor_index,
            target_index: hit.target_index,
            scaling_stat: detail.scaling_stat,
            scaling_rate: detail.scaling_rate,
            metadata_id: hit.metadata_id,
            energy_group_id: metadata.binding.energy_group_id.clone(),
            static_general_damage_bonus: detail.static_general_damage_bonus,
            static_element_damage_bonus: detail.static_element_damage_bonus,
            static_mental_damage_bonus: detail.static_mental_damage_bonus,
            non_crit_damage: detail.non_crit_damage,
            crit_damage: detail.crit_damage,
            crit_rate: detail.crit_rate,
            critical: detail.critical,
            damage: detail.damage,
            rounded_damage: hit.rounded_damage,
            applied_hp_loss: hit.applied_hp_loss,
            crit_sample: detail.crit_sample,
        }
    }
}

impl std::ops::Deref for HitHistory {
    type Target = [SettledHit];

    fn deref(&self) -> &Self::Target {
        &self.settled
    }
}

/// Only two resistance values can apply on a particular impact. The buff
/// is either live or absent, independently of the lane's own critical draw.
pub(super) struct ResistanceSplit<'a> {
    active: bool,
    deadlines: &'a [u64],
    now: u64,
}

pub(super) type VariantDamage = Result<Vec<[u64; 2]>, String>;

impl<'a> ResistanceSplit<'a> {
    pub(super) fn at(state: &'a super::state::GameSimulatorState, target: usize) -> Option<Self> {
        let now = state.mode_clock.relative_us();
        let (active, deadlines) = state
            .reactions
            .temperance
            .as_ref()?
            .resistance(target, now)?;
        Some(Self {
            active,
            deadlines,
            now,
        })
    }

    pub(super) fn alternate(&self, reduction: ExactFraction) -> Result<ExactFraction, String> {
        let delta = ExactFraction::from_ratio(crate::characters::adler::temperance::REDUCTION)?;
        if self.active {
            reduction.sub(delta)
        } else {
            reduction.add(delta)
        }
    }

    pub(super) fn amounts(
        &self,
        primary: [ExactFraction; 2],
        alternate: [ExactFraction; 2],
    ) -> VariantDamage {
        let a = checked_pair(primary[0], primary)?;
        let b = checked_pair(primary[0], alternate)?;
        Ok(self
            .deadlines
            .iter()
            .map(|&until| {
                if (until > self.now) == self.active {
                    a
                } else {
                    b
                }
            })
            .collect())
    }
}

/// A change in exact contact or rounded HP loss can change later callbacks.
/// Reject the speculative group without propagating errors to the primary.
pub(super) fn checked_pair(
    primary: ExactFraction,
    pair: [ExactFraction; 2],
) -> Result<[u64; 2], String> {
    if primary.is_zero() != pair[0].is_zero() {
        return Err("group contact differs".into());
    }
    DamageRoll::alternatives(pair[0], pair[1])
        .ok_or_else(|| "group damage alternatives differ in contact or exceed u64".into())
}
