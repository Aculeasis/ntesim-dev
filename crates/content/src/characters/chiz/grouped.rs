//! A shared market clock selects a price index. Each seed still generates its
//! own chart, compounds exact savings and repays its own principal.
use super::finance::State as Finance;
use crate::characters::RuntimeState;
use crate::simulation::state::GameSimulatorState;
use num_rational::BigRational;
use num_traits::Zero;
use std::{collections::BTreeMap, sync::Arc};

#[derive(Clone, Debug)]
pub(super) struct Lane {
    pub seed: u64,
    pub finance: Finance,
    pub costs: BTreeMap<usize, BigRational>,
}

// Admission snapshots can share unchanged ledgers. A removed lane keeps its
// column so subsequent hits still line up with the group's crit streams.
#[derive(Clone, Debug, Default)]
pub(super) struct Ledgers(Option<Arc<Vec<Option<Lane>>>>);

pub(crate) fn start(state: &mut GameSimulatorState, companions: &[u64]) -> bool {
    for actor in &mut state.actors {
        if let RuntimeState::Chiz(chiz) = &mut actor.character {
            let Some(finance) = chiz.finance.as_deref() else {
                return false;
            };
            if finance.market.is_some() {
                return false;
            }
            chiz.companions.0 = Some(Arc::new(
                companions
                    .iter()
                    .map(|&seed| {
                        Some(Lane {
                            seed,
                            finance: finance.clone(),
                            costs: BTreeMap::new(),
                        })
                    })
                    .collect(),
            ));
        }
    }
    true
}

pub(crate) fn matches(state: &GameSimulatorState, index: usize) -> bool {
    state.actors.iter().all(|actor| match &actor.character {
        RuntimeState::Chiz(chiz) => chiz
            .companions
            .0
            .as_ref()
            .and_then(|lanes| lanes.get(index))
            .is_some_and(Option::is_some),
        _ => true,
    })
}

#[derive(Clone, Debug)]
pub(super) struct Coin {
    pub amount: u128,
    pub companions: Option<Arc<[u128]>>,
}

impl Ledgers {
    pub(super) fn update(
        &mut self,
        primary: &Finance,
        mut change: impl FnMut(&mut Lane) -> Option<()>,
    ) {
        self.apply(primary, |_, lane| change(lane))
    }

    fn apply(&mut self, primary: &Finance, mut change: impl FnMut(usize, &mut Lane) -> Option<()>) {
        let Some(lanes) = &mut self.0 else {
            return;
        };
        // A2 schedules interest only for a positive balance. Outside the
        // market, debt also selects the acquisition multiplier and DSL mode.
        let control = |finance: &Finance| (finance.in_debt(), finance.balance().is_zero());
        let expected = control(primary);
        for (index, slot) in Arc::make_mut(lanes).iter_mut().enumerate() {
            if let Some(lane) = slot
                && (change(index, lane).is_none() || control(&lane.finance) != expected)
            {
                *slot = None;
            }
        }
    }

    pub(super) fn coin(
        &mut self,
        primary: &Finance,
        amount: u128,
        mut capture: impl FnMut(&mut Lane) -> Option<u128>,
    ) -> Coin {
        let mut bases = vec![amount; self.0.as_ref().map_or(0, |lanes| lanes.len())];
        self.apply(primary, |index, lane| {
            let value = capture(lane)?;
            // Zero cancels the delivery and preserves the first forced crit.
            if (value == 0) != (amount == 0) {
                return None;
            }
            bases[index] = value;
            Some(())
        });
        Coin {
            amount,
            companions: bases
                .iter()
                .any(|&value| value != amount)
                .then(|| bases.into()),
        }
    }
}
