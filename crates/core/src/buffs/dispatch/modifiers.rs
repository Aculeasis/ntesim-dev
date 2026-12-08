use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TargetRecipient {
    Index(usize),
    Name(String),
}

impl TargetRecipient {
    pub fn matches_str(&self, target_id: &str) -> bool {
        match self {
            Self::Index(idx) => target_id.parse::<usize>().ok() == Some(*idx),
            Self::Name(name) => name == target_id,
        }
    }

    pub fn matches_index(&self, index: usize) -> bool {
        self.numeric_index() == Some(index)
    }

    fn numeric_index(&self) -> Option<usize> {
        match self {
            Self::Index(idx) => Some(*idx),
            Self::Name(name) => name.parse().ok(),
        }
    }
}

impl From<usize> for TargetRecipient {
    fn from(idx: usize) -> Self {
        Self::Index(idx)
    }
}

impl From<&str> for TargetRecipient {
    fn from(s: &str) -> Self {
        if let Ok(idx) = s.parse::<usize>() {
            Self::Index(idx)
        } else {
            Self::Name(s.to_string())
        }
    }
}

impl From<String> for TargetRecipient {
    fn from(s: String) -> Self {
        if let Ok(idx) = s.parse::<usize>() {
            Self::Index(idx)
        } else {
            Self::Name(s)
        }
    }
}

impl std::fmt::Display for TargetRecipient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Index(idx) => write!(f, "{idx}"),
            Self::Name(name) => write!(f, "{name}"),
        }
    }
}

impl Serialize for TargetRecipient {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self {
            Self::Index(idx) => serializer.serialize_str(&idx.to_string()),
            Self::Name(name) => serializer.serialize_str(name),
        }
    }
}

impl<'de> Deserialize<'de> for TargetRecipient {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct Visitor;
        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = TargetRecipient;
            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a target identifier string or integer")
            }
            fn visit_str<E>(self, value: &str) -> Result<TargetRecipient, E>
            where
                E: serde::de::Error,
            {
                Ok(TargetRecipient::from(value))
            }
            fn visit_string<E>(self, value: String) -> Result<TargetRecipient, E>
            where
                E: serde::de::Error,
            {
                Ok(TargetRecipient::from(value))
            }
            fn visit_u64<E>(self, value: u64) -> Result<TargetRecipient, E>
            where
                E: serde::de::Error,
            {
                Ok(TargetRecipient::Index(value as usize))
            }
            fn visit_i64<E>(self, value: i64) -> Result<TargetRecipient, E>
            where
                E: serde::de::Error,
            {
                if value >= 0 {
                    Ok(TargetRecipient::Index(value as usize))
                } else {
                    Err(serde::de::Error::custom("target index cannot be negative"))
                }
            }
        }
        deserializer.deserialize_any(Visitor)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(
    deny_unknown_fields,
    tag = "type",
    content = "target",
    rename_all = "snake_case"
)]
pub enum BuffRecipient {
    SelfActor,
    ActiveActor,
    TeamAll,
    SpecificActor(usize),
    SpecificTarget(TargetRecipient),
}

impl BuffRecipient {
    pub fn matches_target_str(&self, target_id: &str) -> bool {
        match self {
            Self::SpecificTarget(target) => target.matches_str(target_id),
            _ => false,
        }
    }

    pub fn matches_target_index(&self, index: usize) -> bool {
        match self {
            Self::SpecificTarget(target) => target.matches_index(index),
            _ => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields, tag = "kind", rename_all = "snake_case")]
pub enum BuffDuration {
    Permanent,
    Timed {
        duration_us: u64,
        expires_at_us: u64,
    },
}

impl BuffDuration {
    fn expiry(&self) -> Option<u64> {
        match *self {
            Self::Permanent => None,
            Self::Timed { expires_at_us, .. } => Some(expires_at_us),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields, tag = "policy", rename_all = "snake_case")]
pub enum RefreshPolicy {
    Reset,
    Extend { max_duration_us: Option<u64> },
    Independent,
    IndependentReplaceEarliest,
    Disallow,
}

impl RefreshPolicy {
    fn is_independent(&self) -> bool {
        matches!(self, Self::Independent | Self::IndependentReplaceEarliest)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DecayPolicy {
    AllAtOnce,
    OneByOne,
}

/// Identity of overlapping applications. Shared applications replace the latest
/// source snapshot; PerSource applications retain independent carrier ownership.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BuffStackingScope {
    #[default]
    PerSource,
    Shared,
}

/// Determines whether a managed effect follows its source actor's life state
/// or remains as a captured snapshot after application.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BuffSourceLifetime {
    #[default]
    Snapshot,
    WhileAlive,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BuffDefinition {
    #[serde(default)]
    pub stacking_scope: BuffStackingScope,
    /// Domain-neutral labels for generic queries over managed state. The core
    /// stores and compares these labels but assigns no gameplay meaning to them.
    #[serde(default)]
    pub semantic_tags: std::collections::BTreeSet<String>,
    #[serde(default)]
    pub source_lifetime: BuffSourceLifetime,
    pub id: String,
    pub source: String,
    pub recipient: BuffRecipient,
    pub duration_us: Option<u64>,
    pub refresh_policy: RefreshPolicy,
    pub max_stacks: u32,
    pub decay_policy: DecayPolicy,
    pub stat_modifiers: BTreeMap<String, Ratio>,
}

impl BuffDefinition {
    pub fn validate(&self) -> Result<(), DispatchError> {
        if self.id.is_empty()
            || self.source.is_empty()
            || self.duration_us == Some(0)
            || (self.refresh_policy == RefreshPolicy::IndependentReplaceEarliest
                && self.duration_us.is_none())
            || self.max_stacks == 0
            || self.semantic_tags.iter().any(String::is_empty)
            || self.stat_modifiers.values().any(|r| r.denominator == 0)
        {
            return Err(DispatchError::InvalidBuff(self.id.clone()));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct ActiveBuffInstance {
    pub instance_id: u64,
    #[serde(default)]
    pub stacking_scope: BuffStackingScope,
    #[serde(default)]
    pub semantic_tags: std::collections::BTreeSet<String>,
    #[serde(default)]
    pub source_lifetime: BuffSourceLifetime,
    pub id: String,
    pub source: String,
    pub owner_actor: usize,
    pub recipient: BuffRecipient,
    pub duration: BuffDuration,
    pub refresh_policy: RefreshPolicy,
    pub stacks: u32,
    pub max_stacks: u32,
    pub decay_policy: DecayPolicy,
    pub stat_modifiers: BTreeMap<String, Ratio>,
}

impl ActiveBuffInstance {
    pub fn effective_stacks_at(&self, now_us: u64) -> u32 {
        match self.duration {
            BuffDuration::Permanent => self.stacks,
            BuffDuration::Timed {
                expires_at_us,
                duration_us,
            } => {
                if now_us < expires_at_us {
                    self.stacks
                } else if self.decay_policy == DecayPolicy::OneByOne && duration_us > 0 {
                    let expired_intervals = (now_us - expires_at_us) / duration_us;
                    let decayed_stacks = 1 + expired_intervals;
                    (self.stacks as u64).saturating_sub(decayed_stacks) as u32
                } else {
                    0
                }
            }
        }
    }
}

use std::hash::BuildHasher;
use std::sync::{LazyLock, Mutex, MutexGuard};

#[derive(Clone, Copy, Debug, Default, Eq)]
struct BuffIndex {
    id_bloom: u64,
    target_bloom: u64,
    has_actor_modifiers: bool,
    earliest_expiry: Option<u64>,
}

// The index is derived from the active instances.
impl PartialEq for BuffIndex {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl BuffIndex {
    fn mask(id: &str) -> u64 {
        let hash = crate::fast_hash::FxBuildHasher.hash_one(id);
        (1u64 << (hash & 63)) | (1u64 << ((hash >> 6) & 63))
    }

    fn insert(&mut self, buff: &ActiveBuffInstance) {
        self.id_bloom |= Self::mask(&buff.id);
        if let BuffRecipient::SpecificTarget(target) = &buff.recipient
            && let Some(index) = target.numeric_index()
        {
            self.target_bloom |= 1 << (index & 63);
        }
        self.has_actor_modifiers |= affects_actor_modifiers(&buff.recipient, &buff.stat_modifiers);
        self.include_expiry(buff.duration.expiry());
    }

    fn include_expiry(&mut self, expiry: Option<u64>) {
        if let Some(expiry) = expiry {
            self.earliest_expiry = Some(self.earliest_expiry.map_or(expiry, |old| old.min(expiry)));
        }
    }

    fn may_contain(self, id: &str) -> bool {
        let m = Self::mask(id);
        (self.id_bloom & m) == m
    }
}

type ActorModifiers = BTreeMap<String, Ratio>;
type PartyModifierSlots = Option<Box<[ActorModifierSnapshot; 4]>>;

#[derive(Debug, Default)]
struct ActorModifierSnapshot {
    context: Option<(usize, bool)>,
    stats: Vec<(String, Ratio)>,
    used: usize,
}

#[derive(Debug, Default)]
struct PartyModifiers(Mutex<PartyModifierSlots>);

impl PartyModifiers {
    fn invalidate(&mut self) {
        if let Ok(Some(slots)) = self.0.get_mut() {
            for slot in slots.iter_mut() {
                slot.context = None;
            }
        }
    }
}

impl Clone for PartyModifiers {
    fn clone(&self) -> Self {
        Self::default()
    }
}

impl PartialEq for PartyModifiers {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl Eq for PartyModifiers {}

pub struct CachedActorModifiers<'a> {
    slots: MutexGuard<'a, PartyModifierSlots>,
    actor_index: usize,
}

impl CachedActorModifiers<'_> {
    pub fn entries(&self) -> &[(String, Ratio)] {
        let snapshot = &self.slots.as_ref().expect("resolved party slots")[self.actor_index];
        &snapshot.stats[..snapshot.used]
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct BuffManager {
    pub(super) next_instance_id: u64,
    pub(super) active_buffs: Vec<ActiveBuffInstance>,
    #[serde(skip)]
    index: BuffIndex,
    #[serde(skip)]
    party_modifiers: PartyModifiers,
}

impl BuffManager {
    pub fn instances(&self) -> &[ActiveBuffInstance] {
        &self.active_buffs
    }

    #[inline]
    pub fn may_have_id(&self, id: &str) -> bool {
        self.index.may_contain(id)
    }

    /// False excludes the target. Indices sharing a bit still need the exact recipient check.
    pub fn may_have_target_index(&self, index: usize) -> bool {
        self.index.target_bloom & (1 << (index & 63)) != 0
    }

    pub fn has_actor_modifiers(&self) -> bool {
        self.index.has_actor_modifiers
    }

    fn rebuild_index(&mut self) {
        self.index = BuffIndex::default();
        for buff in &self.active_buffs {
            self.index.insert(buff);
        }
    }

    fn reindex_expiry(&mut self) {
        self.index.earliest_expiry = self
            .active_buffs
            .iter()
            .filter_map(|b| b.duration.expiry())
            .min();
    }

    fn update_expiry(&mut self, previous: Option<u64>, next: Option<u64>) {
        if let Some(previous) = previous
            && self.index.earliest_expiry == Some(previous)
            && next.is_none_or(|next| next > previous)
        {
            self.reindex_expiry();
        } else {
            self.index.include_expiry(next);
        }
    }

    pub fn remove_owned_buff(&mut self, id: &str, source: &str, owner_actor: usize) -> usize {
        let before = self.active_buffs.len();
        let mut actor_modifiers_changed = false;
        self.active_buffs.retain(|buff| {
            let remove = buff.id == id && buff.source == source && buff.owner_actor == owner_actor;
            if remove {
                actor_modifiers_changed |=
                    affects_actor_modifiers(&buff.recipient, &buff.stat_modifiers);
            }
            !remove
        });
        if actor_modifiers_changed {
            self.party_modifiers.invalidate();
        }
        let removed = before - self.active_buffs.len();
        if removed > 0 {
            self.rebuild_index();
        }
        removed
    }
    pub fn remove_target_buff(&mut self, id: &str, source: &str, target: &str) -> usize {
        let before = self.active_buffs.len();
        let recipient = BuffRecipient::SpecificTarget(target.into());
        self.active_buffs
            .retain(|buff| buff.id != id || buff.source != source || buff.recipient != recipient);
        let removed = before - self.active_buffs.len();
        if removed > 0 {
            self.rebuild_index();
        }
        removed
    }
    pub fn remove_owned_target_buff(
        &mut self,
        id: &str,
        source: &str,
        owner_actor: usize,
        target_index: usize,
    ) -> usize {
        let before = self.active_buffs.len();
        self.active_buffs.retain(|buff| {
            buff.id != id
                || buff.source != source
                || buff.owner_actor != owner_actor
                || !buff.recipient.matches_target_index(target_index)
        });
        let removed = before - self.active_buffs.len();
        if removed > 0 {
            self.rebuild_index();
        }
        removed
    }
    /// Application is atomic, including expiry and checked extension. Reset and
    /// Extend capture the new application's values; Disallow retains its snapshot.
    /// Lifecycle definitions sharing a key must agree, even at the stack cap.
    pub fn apply_buff(
        &mut self,
        def: BuffDefinition,
        owner_actor: usize,
        now_us: u64,
    ) -> Result<(), DispatchError> {
        self.apply(def, owner_actor, now_us, 1)
    }

    /// Apply simultaneous stacks that share a single reset deadline and expire together.
    pub fn apply_reset_stacks(
        &mut self,
        def: BuffDefinition,
        owner_actor: usize,
        now_us: u64,
        stacks: u32,
    ) -> Result<(), DispatchError> {
        if stacks == 0 {
            return Ok(());
        }
        if def.refresh_policy != RefreshPolicy::Reset || def.decay_policy != DecayPolicy::AllAtOnce
        {
            return Err(DispatchError::InvalidBuff(def.id));
        }
        self.apply(def, owner_actor, now_us, stacks)
    }

    fn apply(
        &mut self,
        def: BuffDefinition,
        owner_actor: usize,
        now_us: u64,
        stacks: u32,
    ) -> Result<(), DispatchError> {
        def.validate()?;
        let affects_actor = affects_actor_modifiers(&def.recipient, &def.stat_modifiers);
        let deadline = def
            .duration_us
            .map(|dur| {
                now_us
                    .checked_add(dur)
                    .ok_or(DispatchError::ArithmeticOverflow)
            })
            .transpose()?;

        let same_key = |b: &ActiveBuffInstance| {
            b.id == def.id
                && b.recipient == def.recipient
                && (def.stacking_scope == BuffStackingScope::Shared
                    || b.stacking_scope == BuffStackingScope::Shared
                    || (b.source == def.source && b.owner_actor == owner_actor))
        };

        let independent = def.refresh_policy.is_independent();
        let replace_earliest = def.refresh_policy == RefreshPolicy::IndependentReplaceEarliest;
        let mut independent_stacks = 0u32;
        let mut earliest = None;
        let mut existing = None;
        for (index, buff) in self
            .active_buffs
            .iter()
            .enumerate()
            .filter(|(_, b)| same_key(b))
        {
            let stacks = buff.effective_stacks_at(now_us);
            if stacks == 0 {
                continue;
            }
            let old_duration = match buff.duration {
                BuffDuration::Permanent => None,
                BuffDuration::Timed { duration_us, .. } => Some(duration_us),
            };
            if buff.stacking_scope != def.stacking_scope
                || buff.refresh_policy != def.refresh_policy
                || buff.max_stacks != def.max_stacks
                || buff.decay_policy != def.decay_policy
                || buff.semantic_tags != def.semantic_tags
                || buff.source_lifetime != def.source_lifetime
                || old_duration.is_some() != def.duration_us.is_some()
                || (def.decay_policy == DecayPolicy::OneByOne && old_duration != def.duration_us)
                || buff.stat_modifiers.keys().ne(def.stat_modifiers.keys())
            {
                return Err(DispatchError::InvalidBuff(def.id.clone()));
            }
            if independent {
                independent_stacks = independent_stacks
                    .checked_add(stacks)
                    .ok_or(DispatchError::ArithmeticOverflow)?;
            } else {
                existing.get_or_insert(index);
            }
            if replace_earliest
                && let BuffDuration::Timed { expires_at_us, .. } = buff.duration
                && earliest.is_none_or(|candidate| (expires_at_us, index) < candidate)
            {
                earliest = Some((expires_at_us, index));
            }
        }

        if independent_stacks >= def.max_stacks {
            if let Some((previous, index)) = earliest {
                let buff = &mut self.active_buffs[index];
                let actor_modifiers_changed = affects_actor
                    && (buff.owner_actor != owner_actor
                        || buff.stat_modifiers != def.stat_modifiers);
                buff.duration = BuffDuration::Timed {
                    duration_us: def.duration_us.expect("validated timed replacement"),
                    expires_at_us: deadline.expect("validated timed replacement"),
                };
                buff.stat_modifiers = def.stat_modifiers;
                buff.source = def.source;
                buff.owner_actor = owner_actor;
                self.update_expiry(Some(previous), deadline);
                if actor_modifiers_changed {
                    self.party_modifiers.invalidate();
                }
            }
            self.advance_time(now_us);
            return Ok(());
        }

        if let Some(index) = existing {
            let buff = &self.active_buffs[index];
            match &def.refresh_policy {
                RefreshPolicy::Extend { max_duration_us } => {
                    if let (BuffDuration::Timed { expires_at_us, .. }, Some(duration_us)) =
                        (&buff.duration, def.duration_us)
                    {
                        let expiry = expires_at_us
                            .checked_add(duration_us)
                            .ok_or(DispatchError::ArithmeticOverflow)?;
                        let expiry = match max_duration_us {
                            Some(cap) => expiry.min(
                                now_us
                                    .checked_add(*cap)
                                    .ok_or(DispatchError::ArithmeticOverflow)?,
                            ),
                            None => expiry,
                        };
                        let new_stacks = if buff.stacks < buff.max_stacks {
                            buff.stacks + 1
                        } else {
                            buff.stacks
                        };
                        if buff.decay_policy == DecayPolicy::OneByOne && new_stacks > 1 {
                            duration_us
                                .checked_mul(u64::from(new_stacks - 1))
                                .and_then(|tail| expiry.checked_add(tail))
                                .ok_or(DispatchError::ArithmeticOverflow)?;
                        }
                    }
                }
                RefreshPolicy::Reset => {
                    if let Some(expires_at_us) = deadline {
                        let duration_us = def.duration_us.unwrap();
                        let new_stacks = if buff.stacks < buff.max_stacks {
                            buff.stacks + 1
                        } else {
                            buff.stacks
                        };
                        if buff.decay_policy == DecayPolicy::OneByOne && new_stacks > 1 {
                            duration_us
                                .checked_mul(u64::from(new_stacks - 1))
                                .and_then(|tail| expires_at_us.checked_add(tail))
                                .ok_or(DispatchError::ArithmeticOverflow)?;
                        }
                    }
                }
                _ => {}
            }
        } else {
            self.next_instance_id
                .checked_add(1)
                .ok_or(DispatchError::ArithmeticOverflow)?;
        }

        if self.has_due_expiry(now_us) {
            self.advance_time(now_us);
            // Removing prior instances can shift the validated index.
            if existing.is_some() {
                existing = self
                    .active_buffs
                    .iter()
                    .position(|b| same_key(b) && !b.refresh_policy.is_independent());
            }
        }

        if let Some(index) = existing {
            let buff = &mut self.active_buffs[index];
            match &def.refresh_policy {
                RefreshPolicy::Disallow => {}
                RefreshPolicy::Reset | RefreshPolicy::Extend { .. } => {
                    let old_expiry = buff.duration.expiry();
                    let refreshed_duration = match (&def.refresh_policy, &buff.duration, deadline) {
                        (
                            RefreshPolicy::Extend { max_duration_us },
                            BuffDuration::Timed { expires_at_us, .. },
                            Some(_),
                        ) => {
                            let expiry = expires_at_us
                                .checked_add(def.duration_us.unwrap())
                                .ok_or(DispatchError::ArithmeticOverflow)?;
                            let expiry = match max_duration_us {
                                Some(cap) => expiry.min(
                                    now_us
                                        .checked_add(*cap)
                                        .ok_or(DispatchError::ArithmeticOverflow)?,
                                ),
                                None => expiry,
                            };
                            BuffDuration::Timed {
                                duration_us: def.duration_us.unwrap(),
                                expires_at_us: expiry,
                            }
                        }
                        (_, _, Some(expiry)) => BuffDuration::Timed {
                            duration_us: def.duration_us.unwrap(),
                            expires_at_us: expiry,
                        },
                        _ => BuffDuration::Permanent,
                    };
                    let new_stacks = buff.stacks.saturating_add(stacks).min(buff.max_stacks);
                    let actor_modifiers_changed = affects_actor
                        && (buff.stacks != new_stacks
                            || buff.owner_actor != owner_actor
                            || buff.stat_modifiers != def.stat_modifiers);
                    buff.stacks = new_stacks;
                    let new_expiry = refreshed_duration.expiry();
                    buff.duration = refreshed_duration;
                    buff.stat_modifiers = def.stat_modifiers;
                    buff.semantic_tags = def.semantic_tags;
                    buff.source_lifetime = def.source_lifetime;
                    buff.source = def.source;
                    buff.owner_actor = owner_actor;
                    self.update_expiry(old_expiry, new_expiry);
                    if actor_modifiers_changed {
                        self.party_modifiers.invalidate();
                    }
                }
                RefreshPolicy::Independent | RefreshPolicy::IndependentReplaceEarliest => {
                    unreachable!()
                }
            }
        } else {
            let duration = match deadline {
                None => BuffDuration::Permanent,
                Some(expires_at_us) => BuffDuration::Timed {
                    duration_us: def.duration_us.unwrap(),
                    expires_at_us,
                },
            };
            self.next_instance_id = self
                .next_instance_id
                .checked_add(1)
                .ok_or(DispatchError::ArithmeticOverflow)?;
            let buff = ActiveBuffInstance {
                instance_id: self.next_instance_id,
                stacking_scope: def.stacking_scope,
                semantic_tags: def.semantic_tags,
                source_lifetime: def.source_lifetime,
                id: def.id,
                source: def.source,
                owner_actor,
                recipient: def.recipient,
                duration,
                refresh_policy: def.refresh_policy,
                stacks: stacks.min(def.max_stacks),
                max_stacks: def.max_stacks,
                decay_policy: def.decay_policy,
                stat_modifiers: def.stat_modifiers,
            };
            self.index.insert(&buff);
            self.active_buffs.push(buff);
            if affects_actor {
                self.party_modifiers.invalidate();
            }
        }
        Ok(())
    }

    pub fn has_due_expiry(&self, now_us: u64) -> bool {
        self.index
            .earliest_expiry
            .is_some_and(|expiry| expiry <= now_us)
    }

    pub fn advance_time(&mut self, now_us: u64) {
        if !self.has_due_expiry(now_us) {
            return;
        }
        let before = self.active_buffs.len();
        let mut actor_modifiers_changed = false;
        self.active_buffs.retain_mut(|buff| {
            let BuffDuration::Timed {
                duration_us,
                expires_at_us,
            } = &mut buff.duration
            else {
                return true;
            };
            if *expires_at_us <= now_us {
                actor_modifiers_changed |=
                    affects_actor_modifiers(&buff.recipient, &buff.stat_modifiers);
            }
            // A sparse advance can cross several one-stack decay deadlines.
            while *expires_at_us <= now_us {
                if buff.decay_policy != DecayPolicy::OneByOne || buff.stacks <= 1 {
                    return false;
                }
                buff.stacks -= 1;
                *expires_at_us = expires_at_us
                    .checked_add(*duration_us)
                    .expect("validated decay horizon");
            }
            true
        });
        if actor_modifiers_changed {
            self.party_modifiers.invalidate();
        }
        if self.active_buffs.len() != before {
            self.rebuild_index();
        } else {
            self.reindex_expiry();
        }
    }
}

fn affects_actor_modifiers(recipient: &BuffRecipient, modifiers: &ActorModifiers) -> bool {
    !matches!(recipient, BuffRecipient::SpecificTarget(_)) && !modifiers.is_empty()
}

fn add_stacked_modifier(
    total: Ratio,
    per_stack: Ratio,
    stacks: u32,
) -> Result<Ratio, DispatchError> {
    let added = u128::from(per_stack.numerator) * u128::from(stacks);
    let per_stack_d = u128::from(per_stack.denominator);
    let (n, d) = if total.numerator == 0 {
        (added, per_stack_d)
    } else {
        let left = u128::from(total.numerator) * per_stack_d;
        let right = added
            .checked_mul(u128::from(total.denominator))
            .ok_or(DispatchError::ArithmeticOverflow)?;
        (
            left.checked_add(right)
                .ok_or(DispatchError::ArithmeticOverflow)?,
            u128::from(total.denominator) * per_stack_d,
        )
    };
    #[cfg(feature = "performance-diagnostics")]
    crate::performance::modifier_gcd(n, d);
    let (n, d) = crate::formula::reduce_pair(n, d);
    Ok(Ratio {
        numerator: u64::try_from(n).map_err(|_| DispatchError::ArithmeticOverflow)?,
        denominator: u64::try_from(d).map_err(|_| DispatchError::ArithmeticOverflow)?,
    })
}

impl BuffManager {
    /// Reuse an aggregate when all party actors are alive. The caller falls back
    /// to the ordinary query for other liveness sets or when a deadline is due.
    pub fn cached_party_actor_modifiers(
        &self,
        actor_index: usize,
        active_actor: usize,
        now_us: u64,
        living_actor_count: usize,
    ) -> Result<Option<CachedActorModifiers<'_>>, DispatchError> {
        static LIVING_PARTY: LazyLock<[std::collections::BTreeSet<usize>; 5]> =
            LazyLock::new(|| std::array::from_fn(|count| (0..count).collect()));

        if !self.has_actor_modifiers()
            || actor_index >= 4
            || living_actor_count > 4
            || self.has_due_expiry(now_us)
        {
            return Ok(None);
        }
        let Ok(mut slots) = self.party_modifiers.0.try_lock() else {
            return Ok(None);
        };
        let snapshot = &mut slots.get_or_insert_with(Box::default)[actor_index];
        let context = (living_actor_count, actor_index == active_actor);
        if snapshot.context != Some(context) {
            let values = self.get_stat_modifiers_for_actor_with_living_sources_borrowed(
                actor_index,
                active_actor,
                now_us,
                &LIVING_PARTY[living_actor_count],
            )?;
            snapshot.used = values.len();
            for (index, (stat, ratio)) in values.into_iter().enumerate() {
                if let Some((name, value)) = snapshot.stats.get_mut(index) {
                    if name != stat {
                        name.clear();
                        name.push_str(stat);
                    }
                    *value = ratio;
                } else {
                    snapshot.stats.push((stat.into(), ratio));
                }
            }
            snapshot.context = Some(context);
        }
        Ok(Some(CachedActorModifiers { slots, actor_index }))
    }

    pub fn get_stat_modifiers_for_actor(
        &self,
        actor_index: usize,
        active_actor: usize,
        now_us: u64,
    ) -> Result<BTreeMap<String, Ratio>, DispatchError> {
        self.aggregate_modifiers(now_us, None, |buff| match &buff.recipient {
            BuffRecipient::SelfActor => buff.owner_actor == actor_index,
            BuffRecipient::ActiveActor => actor_index == active_actor,
            BuffRecipient::TeamAll => true,
            BuffRecipient::SpecificActor(index) => *index == actor_index,
            BuffRecipient::SpecificTarget(_) => false,
        })
    }

    /// Query actor modifiers while applying explicit owner-life semantics.
    /// Buff owners absent from `living_sources` are inactive only for
    /// `WhileAlive`; snapshot modifiers keep their captured values.
    pub fn get_stat_modifiers_for_actor_with_living_sources(
        &self,
        actor_index: usize,
        active_actor: usize,
        now_us: u64,
        living_sources: &std::collections::BTreeSet<usize>,
    ) -> Result<BTreeMap<String, Ratio>, DispatchError> {
        self.aggregate_modifiers(now_us, Some(living_sources), |buff| match &buff.recipient {
            BuffRecipient::SelfActor => buff.owner_actor == actor_index,
            BuffRecipient::ActiveActor => actor_index == active_actor,
            BuffRecipient::TeamAll => true,
            BuffRecipient::SpecificActor(index) => *index == actor_index,
            BuffRecipient::SpecificTarget(_) => false,
        })
    }

    pub fn get_stat_modifiers_for_actor_with_living_sources_borrowed<'a>(
        &'a self,
        actor_index: usize,
        active_actor: usize,
        now_us: u64,
        living_sources: &std::collections::BTreeSet<usize>,
    ) -> Result<Vec<(&'a str, Ratio)>, DispatchError> {
        self.aggregate_modifiers_borrowed(now_us, Some(living_sources), |buff| {
            match &buff.recipient {
                BuffRecipient::SelfActor => buff.owner_actor == actor_index,
                BuffRecipient::ActiveActor => actor_index == active_actor,
                BuffRecipient::TeamAll => true,
                BuffRecipient::SpecificActor(index) => *index == actor_index,
                BuffRecipient::SpecificTarget(_) => false,
            }
        })
    }

    pub fn get_stat_modifiers_for_target(
        &self,
        target_id: &str,
        now_us: u64,
    ) -> Result<BTreeMap<String, Ratio>, DispatchError> {
        self.aggregate_modifiers(now_us, None, |buff| {
            buff.recipient.matches_target_str(target_id)
        })
    }

    pub fn get_stat_modifier_for_target_index(
        &self,
        target_index: usize,
        now_us: u64,
        stat: &str,
    ) -> Result<Ratio, DispatchError> {
        if !self.may_have_target_index(target_index) {
            return Ok(Ratio::zero());
        }
        let mut entry = Ratio::zero();
        for buff in &self.active_buffs {
            let stacks = buff.effective_stacks_at(now_us);
            if stacks == 0 || !buff.recipient.matches_target_index(target_index) {
                continue;
            }
            if let Some(ratio) = buff.stat_modifiers.get(stat) {
                entry = add_stacked_modifier(entry, *ratio, stacks)?;
            }
        }
        Ok(entry)
    }

    /// Sum active stacks carrying an exact caller-defined tag on one target.
    /// The manager treats tags as opaque labels; domain policy belongs to the
    /// caller. Expired instances are excluded at the supplied simulation time.
    pub fn active_tagged_stacks_for_target(
        &self,
        target_id: &str,
        tag: &str,
        now_us: u64,
    ) -> Result<u32, DispatchError> {
        let mut total = 0u32;
        for buff in &self.active_buffs {
            let stacks = buff.effective_stacks_at(now_us);
            if stacks > 0
                && buff.semantic_tags.contains(tag)
                && buff.recipient.matches_target_str(target_id)
            {
                total = total
                    .checked_add(stacks)
                    .ok_or(DispatchError::ArithmeticOverflow)?;
            }
        }
        Ok(total)
    }

    pub fn active_tagged_stacks_for_target_index(
        &self,
        target_index: usize,
        tag: &str,
        now_us: u64,
    ) -> Result<u32, DispatchError> {
        if !self.may_have_target_index(target_index) {
            return Ok(0);
        }
        let mut total = 0u32;
        for buff in &self.active_buffs {
            let stacks = buff.effective_stacks_at(now_us);
            if stacks > 0
                && buff.semantic_tags.contains(tag)
                && buff.recipient.matches_target_index(target_index)
            {
                total = total
                    .checked_add(stacks)
                    .ok_or(DispatchError::ArithmeticOverflow)?;
            }
        }
        Ok(total)
    }

    pub fn aggregate_modifiers_borrowed<'a>(
        &'a self,
        now_us: u64,
        living_sources: Option<&std::collections::BTreeSet<usize>>,
        applies: impl Fn(&ActiveBuffInstance) -> bool,
    ) -> Result<Vec<(&'a str, Ratio)>, DispatchError> {
        let mut result: Vec<(&'a str, Ratio)> = Vec::new();
        for buff in &self.active_buffs {
            let stacks = buff.effective_stacks_at(now_us);
            if stacks == 0 {
                continue;
            }

            if applies(buff) {
                let source_is_active = match (buff.source_lifetime, living_sources) {
                    (BuffSourceLifetime::WhileAlive, Some(living)) => {
                        living.contains(&buff.owner_actor)
                    }
                    (BuffSourceLifetime::WhileAlive, None) => {
                        return Err(DispatchError::MissingSourceLivenessContext);
                    }
                    (BuffSourceLifetime::Snapshot, _) => true,
                };
                if !source_is_active {
                    continue;
                }
                for (stat, ratio) in &buff.stat_modifiers {
                    if let Some((_, total)) = result.iter_mut().find(|(name, _)| *name == stat) {
                        *total = add_stacked_modifier(*total, *ratio, stacks)?;
                    } else {
                        result.push((stat, add_stacked_modifier(Ratio::zero(), *ratio, stacks)?));
                    }
                }
            }
        }
        Ok(result)
    }

    fn aggregate_modifiers(
        &self,
        now_us: u64,
        living_sources: Option<&std::collections::BTreeSet<usize>>,
        applies: impl Fn(&ActiveBuffInstance) -> bool,
    ) -> Result<BTreeMap<String, Ratio>, DispatchError> {
        let borrowed = self.aggregate_modifiers_borrowed(now_us, living_sources, applies)?;
        let mut result = BTreeMap::new();
        for (stat, ratio) in borrowed {
            result.insert(stat.to_string(), ratio);
        }
        Ok(result)
    }
}
