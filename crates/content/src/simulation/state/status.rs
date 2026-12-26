use super::target::TargetRuntime;
use crate::formula::Ratio;
use crate::simulation::ExactFraction;
use std::collections::BTreeMap;
/// Content-owned values for one timed stat application. Core owns its keying,
/// compatibility, refresh and expiry behavior after this declaration is made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TimedBuffDeclaration {
    pub(crate) id: String,
    pub(crate) source: String,
    pub(crate) recipient: ntesim_core::buffs::dispatch::BuffRecipient,
    pub(crate) duration_us: u64,
    pub(crate) stacking_scope: ntesim_core::buffs::dispatch::BuffStackingScope,
    pub(crate) refresh_policy: ntesim_core::buffs::dispatch::RefreshPolicy,
    pub(crate) max_stacks: u32,
    pub(crate) decay_policy: ntesim_core::buffs::dispatch::DecayPolicy,
    pub(crate) stat_modifiers: BTreeMap<String, ExactFraction>,
}

impl TimedBuffDeclaration {
    /// One per-source stack whose original deadline cannot be refreshed.
    pub(crate) fn nonrefreshing(
        id: &str,
        source: &str,
        recipient: ntesim_core::buffs::dispatch::BuffRecipient,
        duration_us: u64,
        stat_modifiers: BTreeMap<String, ExactFraction>,
    ) -> Self {
        Self {
            refresh_policy: ntesim_core::buffs::dispatch::RefreshPolicy::Disallow,
            ..Self::reset(
                id,
                source,
                recipient,
                duration_us,
                ntesim_core::buffs::dispatch::BuffStackingScope::PerSource,
                stat_modifiers,
            )
        }
    }

    pub(crate) fn reset(
        id: &str,
        source: &str,
        recipient: ntesim_core::buffs::dispatch::BuffRecipient,
        duration_us: u64,
        stacking_scope: ntesim_core::buffs::dispatch::BuffStackingScope,
        stat_modifiers: BTreeMap<String, ExactFraction>,
    ) -> Self {
        Self {
            id: id.into(),
            source: source.into(),
            recipient,
            duration_us,
            stacking_scope,
            refresh_policy: ntesim_core::buffs::dispatch::RefreshPolicy::Reset,
            max_stacks: 1,
            decay_policy: ntesim_core::buffs::dispatch::DecayPolicy::AllAtOnce,
            stat_modifiers,
        }
    }
}

pub(crate) struct TargetStatusDeclaration<R = BTreeMap<String, ExactFraction>> {
    pub(crate) source_actor: usize,
    pub(crate) source: String,
    pub(crate) target_index: usize,
    pub(crate) id: String,
    pub(crate) now_us: u64,
    pub(crate) duration_us: u64,
    pub(crate) reductions: R,
}

struct ManagedBuffApplication {
    definition: ntesim_core::buffs::dispatch::BuffDefinition,
    owner_actor: usize,
    now_us: u64,
}

fn apply_managed_buff(
    buffs: &mut ntesim_core::buffs::dispatch::BuffManager,
    application: ManagedBuffApplication,
) -> Result<(), String> {
    buffs
        .apply_buff(
            application.definition,
            application.owner_actor,
            application.now_us,
        )
        .map_err(|error| format!("buff application failed: {error:?}"))
}

pub(crate) fn apply_timed_buff(
    buffs: &mut ntesim_core::buffs::dispatch::BuffManager,
    declaration: TimedBuffDeclaration,
    owner_actor: usize,
    now_us: u64,
) -> Result<(), String> {
    apply_timed_buff_with_lifecycle(
        buffs,
        declaration,
        owner_actor,
        now_us,
        ntesim_core::buffs::dispatch::BuffSourceLifetime::Snapshot,
    )
}

pub(crate) fn apply_timed_buff_with_lifecycle(
    buffs: &mut ntesim_core::buffs::dispatch::BuffManager,
    declaration: TimedBuffDeclaration,
    owner_actor: usize,
    now_us: u64,
    source_lifetime: ntesim_core::buffs::dispatch::BuffSourceLifetime,
) -> Result<(), String> {
    use ntesim_core::buffs::dispatch::BuffDefinition;
    let stat_modifiers = declaration
        .stat_modifiers
        .into_iter()
        .map(|(key, value)| {
            Ok((
                key,
                Ratio {
                    numerator: u64::try_from(value.numerator)
                        .map_err(|_| "buff numerator exceeds u64")?,
                    denominator: u64::try_from(value.denominator)
                        .map_err(|_| "buff denominator exceeds u64")?,
                },
            ))
        })
        .collect::<Result<BTreeMap<_, _>, String>>()?;
    apply_managed_buff(
        buffs,
        ManagedBuffApplication {
            definition: BuffDefinition {
                stacking_scope: declaration.stacking_scope,
                semantic_tags: Default::default(),
                source_lifetime,
                id: declaration.id,
                source: declaration.source,
                recipient: declaration.recipient,
                duration_us: Some(declaration.duration_us),
                refresh_policy: declaration.refresh_policy,
                max_stacks: declaration.max_stacks,
                decay_policy: declaration.decay_policy,
                stat_modifiers,
            },
            owner_actor,
            now_us,
        },
    )
}

pub(crate) fn apply_target_status(
    buffs: &mut ntesim_core::buffs::dispatch::BuffManager,
    declaration: TargetStatusDeclaration,
) -> Result<(), String> {
    let owner = declaration.source_actor;
    let now = declaration.now_us;
    let definition = target_status_definition(
        declaration,
        ntesim_core::buffs::dispatch::RefreshPolicy::Reset,
    )?;
    apply_managed_buff(
        buffs,
        ManagedBuffApplication {
            definition,
            owner_actor: owner,
            now_us: now,
        },
    )
    .map_err(|error| format!("target status application failed: {error}"))
}

fn resistance_modifiers<K: std::fmt::Display>(
    reductions: impl IntoIterator<Item = (K, ExactFraction)>,
) -> Result<BTreeMap<String, Ratio>, String> {
    reductions
        .into_iter()
        .map(|(element, value)| {
            Ok((
                format!("resistance_reduction:{element}"),
                Ratio {
                    numerator: u64::try_from(value.numerator)
                        .map_err(|_| "status numerator exceeds u64")?,
                    denominator: u64::try_from(value.denominator)
                        .map_err(|_| "status denominator exceeds u64")?,
                },
            ))
        })
        .collect()
}

pub(crate) fn target_status_definition<K: std::fmt::Display>(
    declaration: TargetStatusDeclaration<impl IntoIterator<Item = (K, ExactFraction)>>,
    refresh_policy: ntesim_core::buffs::dispatch::RefreshPolicy,
) -> Result<ntesim_core::buffs::dispatch::BuffDefinition, String> {
    use ntesim_core::buffs::dispatch::{
        BuffDefinition, BuffRecipient, BuffStackingScope, DecayPolicy,
    };
    let stat_modifiers = resistance_modifiers(declaration.reductions)?;
    Ok(BuffDefinition {
        stacking_scope: BuffStackingScope::PerSource,
        semantic_tags: Default::default(),
        source_lifetime: Default::default(),
        id: declaration.id,
        source: declaration.source,
        recipient: BuffRecipient::SpecificTarget(declaration.target_index.into()),
        duration_us: Some(declaration.duration_us),
        refresh_policy,
        max_stacks: 1,
        decay_policy: DecayPolicy::AllAtOnce,
        stat_modifiers,
    })
}

/// Apply an owner-declared target status carrying opaque semantic labels and a
/// caller-specified stack cap. Core owns lifecycle and storage; content owns
/// status meaning and the evidence-backed application policy.
pub(crate) fn apply_target_tagged_status(
    buffs: &mut ntesim_core::buffs::dispatch::BuffManager,
    declaration: TargetStatusDeclaration,
    semantic_tags: std::collections::BTreeSet<String>,
    max_stacks: u32,
    refresh_policy: ntesim_core::buffs::dispatch::RefreshPolicy,
    decay_policy: ntesim_core::buffs::dispatch::DecayPolicy,
) -> Result<(), String> {
    use ntesim_core::buffs::dispatch::{BuffDefinition, BuffRecipient, BuffStackingScope};
    if max_stacks == 0 {
        return Err("target status max_stacks must be positive".into());
    }
    let stat_modifiers = resistance_modifiers(declaration.reductions)?;
    let definition = BuffDefinition {
        stacking_scope: BuffStackingScope::PerSource,
        semantic_tags,
        source_lifetime: Default::default(),
        id: declaration.id,
        source: declaration.source,
        recipient: BuffRecipient::SpecificTarget(declaration.target_index.into()),
        duration_us: Some(declaration.duration_us),
        refresh_policy,
        max_stacks,
        decay_policy,
        stat_modifiers,
    };
    buffs
        .apply_buff(definition, declaration.source_actor, declaration.now_us)
        .map_err(|error| format!("tagged target status application failed: {error:?}"))
}

pub(crate) fn target_has_status(
    buffs: &ntesim_core::buffs::dispatch::BuffManager,
    source_actor: usize,
    source: &str,
    target_index: usize,
    id: &str,
) -> bool {
    buffs
        .target_instances(target_index)
        .any(|buff| buff.owner_actor == source_actor && buff.source == source && buff.id == id)
}

pub(crate) fn target_status_count(
    buffs: &ntesim_core::buffs::dispatch::BuffManager,
    target_index: usize,
) -> usize {
    buffs.target_instances(target_index).count()
}

pub(crate) fn target_tagged_status_stacks(
    buffs: &ntesim_core::buffs::dispatch::BuffManager,
    target_index: usize,
    semantic_tag: &str,
    now_us: u64,
) -> Result<u32, String> {
    buffs
        .active_tagged_stacks_for_target_index(target_index, semantic_tag, now_us)
        .map_err(|error| format!("target status stack query failed: {error:?}"))
}

pub(crate) fn owned_status_counts(
    buffs: &ntesim_core::buffs::dispatch::BuffManager,
    targets: &[TargetRuntime],
    source_actor: usize,
) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for id in owned_status_ids(buffs, targets, source_actor) {
        *counts.entry(id.to_owned()).or_default() += 1;
    }
    counts
}

pub(crate) fn owned_status_ids<'a>(
    buffs: &'a ntesim_core::buffs::dispatch::BuffManager,
    targets: &'a [TargetRuntime],
    source_actor: usize,
) -> impl Iterator<Item = &'a str> {
    use ntesim_core::buffs::dispatch::{BuffRecipient, TargetRecipient};
    buffs.instances().iter().filter_map(move |buff| {
        if buff.owner_actor != source_actor {
            return None;
        }
        let target = match &buff.recipient {
            BuffRecipient::SpecificTarget(TargetRecipient::Index(idx)) => *idx,
            BuffRecipient::SpecificTarget(TargetRecipient::Name(name)) => name.parse().ok()?,
            _ => return None,
        };
        (targets.get(target)?.hp_current > 0).then_some(buff.id.as_str())
    })
}

pub(crate) fn target_resistance_reduction(
    buffs: &ntesim_core::buffs::dispatch::BuffManager,
    target_index: usize,
    element: &str,
) -> Result<ExactFraction, String> {
    if !buffs.may_have_target_index(target_index) {
        return ExactFraction::new(0, 1);
    }
    const PREFIX: &[u8] = b"resistance_reduction:";
    let mut stack = [0u8; 128];
    let key_owned: String;
    let key: &str = if PREFIX.len() + element.len() <= stack.len() {
        stack[..PREFIX.len()].copy_from_slice(PREFIX);
        stack[PREFIX.len()..PREFIX.len() + element.len()].copy_from_slice(element.as_bytes());
        std::str::from_utf8(&stack[..PREFIX.len() + element.len()])
            .expect("UTF-8 prefix plus UTF-8 element")
    } else {
        key_owned = format!("resistance_reduction:{element}");
        &key_owned
    };
    buffs
        .target_instances(target_index)
        .filter_map(|buff| Some((*buff.stat_modifiers.get(key)?, buff.stacks)))
        .try_fold(ExactFraction::new(0, 1)?, |sum, (value, stacks)| {
            sum.add(ExactFraction::new(
                u128::from(value.numerator) * u128::from(stacks),
                value.denominator.into(),
            )?)
        })
}
