//! An admitted sample keeps only its row-specific data. Store each dynamic
//! metric name once and defer padding absent values until a snapshot needs it.
use super::{CompensatedSum, model::*};
use ntesim_content::simulation::RotationWarning;
use ntesim_contracts::TimeBasisPair;
use std::borrow::Cow;
use std::collections::BTreeMap;

pub(super) struct Row {
    pub sample: Sample,
    pub rotation_warnings: Vec<RotationWarning>,
    pub targets: Vec<f64>,
    pub bins: DamageBins,
}

// Most per-second totals are small. Keep the public observation and every
// addition in u128, and narrow only the stored values that fit exactly.
pub(super) enum DamageBins {
    Small(Box<[u32]>),
    Wide(Vec<u128>),
}

impl DamageBins {
    fn new(bins: Vec<u128>) -> Self {
        if bins.iter().all(|&value| value <= u128::from(u32::MAX)) {
            Self::Small(bins.into_iter().map(|value| value as u32).collect())
        } else {
            Self::Wide(bins)
        }
    }

    pub(super) fn amount(&self, index: usize) -> u128 {
        match self {
            Self::Small(values) => values.get(index).copied().map_or(0, u128::from),
            Self::Wide(values) => values.get(index).copied().unwrap_or(0),
        }
    }

    pub(super) fn coarsen(&mut self, width: u64, target: u64) {
        match self {
            Self::Wide(bins) => super::Collector::coarsen(bins, width, target),
            Self::Small(values) => {
                let mut bins = values.iter().copied().map(u128::from).collect();
                super::Collector::coarsen(&mut bins, width, target);
                *self = Self::new(bins);
            }
        }
    }
}

#[test]
fn merging_stored_bins_keeps_carries_beyond_u32_and_u64() {
    let mut bins = DamageBins::new(vec![u32::MAX.into(), 1, 7]);
    assert!(matches!(bins, DamageBins::Small(_)));
    bins.coarsen(1, 2);
    assert_eq!(bins.amount(0), 1_u128 << 32);
    assert_eq!(bins.amount(1), 7);
    assert_eq!(bins.amount(2), 0);
    bins.coarsen(2, 4);
    assert_eq!(bins.amount(0), (1_u128 << 32) + 7);
    let mut bins = DamageBins::new(vec![u64::MAX.into(), 3]);
    bins.coarsen(1, 2);
    assert_eq!(bins.amount(0), (1_u128 << 64) + 2);
}

// Stable rotations produce the same keys in every trial. Store row numbers
// only after the first gap, without expanding a rare key to the full length.
#[derive(Default)]
pub(super) struct Column<V> {
    prefix: Vec<V>,
    sparse: Vec<(usize, V)>,
}

impl<V> Column<V> {
    fn push(&mut self, row: usize, value: V) {
        if row == self.prefix.len() {
            self.prefix.push(value);
        } else {
            self.sparse.push((row, value));
        }
    }

    // Statistics sort their input. Expand into scratch space to keep damage
    // paired with its own clock in this and every subsequent snapshot.
    pub(super) fn expand(&self, buf: &mut Vec<f64>, n: usize, value: impl Fn(&V) -> f64) {
        buf.clear();
        buf.extend(self.prefix.iter().map(&value));
        buf.resize(n, 0.);
        for (index, v) in &self.sparse {
            buf[*index] = value(v);
        }
    }
}

type Sparse<K, V> = BTreeMap<K, Column<V>>;
type Metrics = BTreeMap<&'static str, Vec<f64>>;

#[derive(Default)]
pub(super) struct ActorColumns {
    pub metrics: Metrics,
    pub field: Vec<TimeBasisPair<u64>>,
    pub actions: Sparse<Cow<'static, str>, f64>,
    pub action_damage: BTreeMap<Cow<'static, str>, CompensatedSum>,
}

pub(super) struct Columns {
    pub actors: Vec<ActorColumns>,
    pub support: Metrics,
    pub sources: Sparse<SourceKey, (f64, f64)>,
    pub energy: Sparse<EnergyKey, (f64, f64, f64)>,
    pub reactions: Sparse<String, u32>,
}

// Most trials visit the same ordered keys. Compare their common prefix once
// and use map lookups only for a divergent suffix.
fn append_sparse<K: Ord, V: Default>(
    columns: &mut Sparse<K, V>,
    row: usize,
    entries: BTreeMap<K, V>,
) {
    let mut entries = entries.into_iter().peekable();
    for (key, column) in columns.iter_mut() {
        let Some((_, value)) = entries.next_if(|(candidate, _)| candidate == key) else {
            break;
        };
        column.push(row, value);
    }
    for (key, value) in entries {
        columns.entry(key).or_default().push(row, value);
    }
}

impl Columns {
    pub(super) fn new(actors: usize) -> Self {
        Self {
            actors: (0..actors).map(|_| ActorColumns::default()).collect(),
            support: Metrics::new(),
            sources: Sparse::new(),
            energy: Sparse::new(),
            reactions: Sparse::new(),
        }
    }

    pub(super) fn append(&mut self, index: usize, row: Observation) -> Row {
        for key in SUPPORT_METRICS {
            self.support.entry(key).or_default().push(row.support[key]);
        }
        for (i, (actions, damage)) in row.actions.into_iter().zip(row.action_damage).enumerate() {
            let actor = &mut self.actors[i];
            for key in ACTOR_METRICS {
                let column = actor.metrics.entry(key).or_default();
                let value = row.actors[i][key];
                // An empty column represents all zeros until the first contribution.
                if column.is_empty() {
                    if value.to_bits() == 0 {
                        continue;
                    }
                    column.reserve(index + 1);
                    column.resize(index, 0.);
                }
                column.push(value);
            }
            actor.field.push(row.field_times[i]);
            append_sparse(&mut actor.actions, index, actions);
            for (kind, amount) in damage {
                actor.action_damage.entry(kind).or_default().add(amount);
            }
        }
        append_sparse(&mut self.sources, index, row.sources);
        append_sparse(&mut self.energy, index, row.energy);
        append_sparse(&mut self.reactions, index, row.reactions);
        Row {
            sample: row.sample,
            rotation_warnings: row.rotation_warnings,
            targets: row.targets,
            bins: DamageBins::new(row.bins),
        }
    }
}
