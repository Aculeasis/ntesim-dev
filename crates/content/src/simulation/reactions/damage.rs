use super::*;
use crate::simulation::hit_history::{HitDetails, SettledHit};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReactionSnapshot {
    pub command_index: usize,
    pub switch_origin: Option<GameSwitchOrigin>,
    pub owner_index: usize,
    pub level: u32,
    pub cycle_intensity: ExactFraction,
    /// Captured owner element for Blossom and Scorch.
    pub element_key: String,
}

pub(in crate::simulation) fn fraction_greater(
    left: &ExactFraction,
    right: &ExactFraction,
) -> Result<bool, String> {
    Ok(left.try_cmp(*right).map_err(String::from)?.is_gt())
}

pub(crate) fn element_from_key(key: &str) -> Option<ntesim_data::constants::character::Element> {
    use ntesim_data::constants::character::Element;
    Some(match key {
        "COSMOS" => Element::Cosmos,
        "NATURE" => Element::Nature,
        "INCANTATION" => Element::Incantation,
        "CHAOS" => Element::Chaos,
        "PSYCHE" => Element::Psyche,
        "LAKSHANA" => Element::Lakshana,
        _ => return None,
    })
}

pub(super) struct ReactionResistance {
    pub factor: ExactFraction,
    pub alternate: Option<Result<ExactFraction, String>>,
}

pub(super) fn element_resistance(
    ctx: &EventContext<'_>,
    target_index: usize,
    snapshot: &ReactionSnapshot,
) -> Result<ReactionResistance, String> {
    let element_key = snapshot.element_key.as_str();
    let target = &ctx.request.targets[target_index];
    let resistance = target
        .elemental_resistances
        .get(element_key)
        .copied()
        .unwrap_or(target.resistance);
    let element_tag: std::borrow::Cow<'static, str> = match element_key {
        "COSMOS" => "ECharacterElementType::CHARACTER_ELEMENT_TYPE_COSMOS".into(),
        "NATURE" => "ECharacterElementType::CHARACTER_ELEMENT_TYPE_NATURE".into(),
        "INCANTATION" => "ECharacterElementType::CHARACTER_ELEMENT_TYPE_INCANTATION".into(),
        "CHAOS" => "ECharacterElementType::CHARACTER_ELEMENT_TYPE_CHAOS".into(),
        "PSYCHE" => "ECharacterElementType::CHARACTER_ELEMENT_TYPE_PSYCHE".into(),
        "LAKSHANA" => "ECharacterElementType::CHARACTER_ELEMENT_TYPE_LAKSHANA".into(),
        "MENTAL" => "ECharacterElementType::CHARACTER_ELEMENT_TYPE_MENTAL".into(),
        other => format!("ECharacterElementType::CHARACTER_ELEMENT_TYPE_{other}").into(),
    };
    let mut reduction = super::super::state::target_resistance_reduction(
        &ctx.state.buffs,
        target_index,
        &element_tag,
    )?;
    reduction = crate::gear::source_stats::reaction_reduction(
        reduction,
        element_key,
        &ctx.request.actors[snapshot.owner_index],
        |key| buff_stat(ctx, snapshot.owner_index, key),
    )?;
    reduction = reduction.add(
        ctx.request.actors[snapshot.owner_index]
            .static_stats
            .combat_modifiers
            .penetration(element_key)?,
    )?;
    let resistance = ExactFraction::from_ratio(resistance)?;
    let alternate = super::super::hit_history::ResistanceSplit::at(ctx.state, target_index)
        .filter(|_| element_from_key(element_key).is_some())
        .map(|split| resistance_factor(resistance, split.alternate(reduction)?));
    Ok(ReactionResistance {
        factor: resistance_factor(resistance, reduction)?,
        alternate,
    })
}

pub(super) fn base_with_intensity(
    kind: ntesim_data::reaction_values::ReactionDamage,
    level: u32,
    cycle_intensity: ExactFraction,
) -> Result<ExactFraction, String> {
    let base = ntesim_data::reaction_values::base_at_level(kind, level)?;
    let factor =
        ExactFraction::new(1, 1)?.add(cycle_intensity.div(ExactFraction::new(600, 1)?)?)?;
    ExactFraction::new(base.into(), 1)?.mul(factor)
}

struct ReactionMetadataCacheEntry {
    effect_id: String,
    damage_kind: DamageKind,
    element: Option<DamageElement>,
    damage_type_ex: String,
    fixed_crit_rate: Option<ExactFraction>,
    metadata: std::sync::Arc<ActionPacketMetadata>,
}

impl ReactionMetadataCacheEntry {
    fn matches(
        &self,
        effect_id: &str,
        damage_kind: DamageKind,
        element: &Option<DamageElement>,
        damage_type_ex: &str,
        fixed_crit_rate: Option<ExactFraction>,
    ) -> bool {
        self.effect_id == effect_id
            && self.damage_kind == damage_kind
            && self.element == *element
            && self.damage_type_ex == damage_type_ex
            && self.fixed_crit_rate == fixed_crit_rate
    }
}

static REACTION_METADATA_CACHE: std::sync::LazyLock<
    std::sync::RwLock<Vec<ReactionMetadataCacheEntry>>,
> = std::sync::LazyLock::new(std::sync::RwLock::default);

pub(in crate::simulation) fn cached_reaction_metadata(
    effect_id: &str,
    damage_kind: DamageKind,
    element: Option<DamageElement>,
    damage_type_ex: &str,
    fixed_crit_rate: Option<ExactFraction>,
) -> Result<std::sync::Arc<ActionPacketMetadata>, String> {
    if let Ok(cache) = REACTION_METADATA_CACHE.read()
        && let Some(entry) = cache.iter().find(|entry| {
            entry.matches(
                effect_id,
                damage_kind,
                &element,
                damage_type_ex,
                fixed_crit_rate,
            )
        })
    {
        return Ok(entry.metadata.clone());
    }
    let mut meta = reaction_metadata(effect_id, damage_kind, element.clone(), damage_type_ex)?;
    if let Some(fixed) = fixed_crit_rate {
        meta.packet_mut().fixed_crit_rate = Some(fixed);
    }
    let built = std::sync::Arc::new(meta);
    if let Ok(mut cache) = REACTION_METADATA_CACHE.write() {
        if let Some(existing) = cache.iter().find(|entry| {
            entry.matches(
                effect_id,
                damage_kind,
                &element,
                damage_type_ex,
                fixed_crit_rate,
            )
        }) {
            return Ok(existing.metadata.clone());
        }
        if cache.len() < 64 {
            cache.push(ReactionMetadataCacheEntry {
                effect_id: effect_id.to_owned(),
                damage_kind,
                element,
                damage_type_ex: damage_type_ex.to_owned(),
                fixed_crit_rate,
                metadata: built.clone(),
            });
        }
    }
    Ok(built)
}

pub(in crate::simulation) fn reaction_metadata(
    effect_id: &str,
    damage_kind: DamageKind,
    element: Option<DamageElement>,
    damage_type_ex: &str,
) -> Result<ActionPacketMetadata, String> {
    let provenance = MetadataProvenance::Modeled;
    let zero = ExactFraction::new(0, 1)?;
    let mut semantic_tags = BTreeSet::from([REACTION_DAMAGE_TAG.into()]);
    match effect_id {
        super::scorch::SCORCH_STATUS_ID => {
            semantic_tags.insert(crate::characters::packet_semantics::DOT_DAMAGE_TAG.into());
        }
        super::hexed::FOLLOWUP_EFFECT_ID => {
            semantic_tags.insert("hexed_followup".into());
            semantic_tags.insert(crate::characters::packet_semantics::FOLLOW_UP_DAMAGE_TAG.into());
        }
        _ => {}
    }
    Ok(ActionPacketMetadata {
        action: ActionMetadata {
            categories: BTreeSet::from([ActionCategory::Other]),
            gameplay_tags: vec![REACTION_DAMAGE_TAG.into()],
            ability_id: REACTION_SOURCE.into(),
            native_ability_index: None,
            input_role: Some(InputActionRole::Other),
            input_role_provenance: Some(provenance.clone()),
            primary_slot: None,
            source_evidence: None,
            identity_evidence: None,
            provenance: provenance.clone(),
        }
        .into(),
        packet: PacketMetadata {
            damage_effect_id: effect_id.into(),
            native_ga_name: None,
            native_damage_type_ex: damage_type_ex.into(),
            native_damage_source_category: None,
            damage_kind,
            element,
            fixed_crit_rate: Some(zero),
            fixed_crit_rate_provenance: Some(provenance.clone()),
            unbal_value: Some(zero),
            unbal_value_provenance: Some(provenance.clone()),
            semantic_tags,
            semantic_provenance: Some(provenance.clone()),
            source_evidence: None,
            provenance: provenance.clone(),
            packet_kind: crate::simulation::metadata::PacketClassification::Standard,
        }
        .into(),
        binding: ActionPacketBinding {
            retained_playback: false,
            energy_group_id: None,
            kind: ActionPacketBindingKind::OwnerChild,
            initiating_ability_id: REACTION_SOURCE.into(),
            packet_ga_name: None,
            provenance: Some(provenance),
        },
    })
}

/// Wearer effects use exact damage. Team sets require HP loss after rounding.
pub(super) fn observe_hit(
    ctx: &mut EventContext<'_>,
    hit_index: usize,
    command_index: usize,
    metadata: &ActionPacketMetadata,
    damage: ExactFraction,
    critical: bool,
) -> Result<(), String> {
    let hit = &ctx.hits[hit_index];
    let actor_index = hit.actor_index;
    let target_index = hit.target_index;
    let time_us = hit.time_us;
    let applied_hp_loss = hit.applied_hp_loss;
    let wearer_hit = !damage.is_zero() && ctx.state.actors[actor_index].hp > 0;
    if wearer_hit {
        crate::gear::on_reaction_hit(
            &mut ctx.equipment_hit(
                command_index,
                actor_index,
                target_index,
                &metadata.action.ability_id,
                metadata,
            ),
            critical,
        )?;
    }
    let mut callback = crate::runtime_api::CallbackContext {
        request: ctx.request,
        state: ctx.state,
        queue: ctx.queue,
        sequence: ctx.sequence,
        trace: ctx.trace,
    };
    if wearer_hit {
        crate::gear::on_broken_target_hit(&mut callback, actor_index, target_index)?;
    }
    if applied_hp_loss == 0 {
        return Ok(());
    }
    crate::registry::observe_cycle_hit(&mut callback, hit_index, ctx.hits)?;
    crate::gear::on_team_hit(&mut callback, actor_index, &metadata.packet, time_us)
}

/// Shared trace identity for ordinary and triggered reaction damage.
pub(super) fn trace_damage(
    ctx: &mut EventContext<'_>,
    hit_index: usize,
    from_actor: usize,
    data: Option<GameEventPayload>,
) {
    if ctx.state.record_detail {
        ctx.trace.detail(|| GameEventReceipt {
            time_us: ctx.state.current_time_us,
            phase: "ReactionOrBreak".into(),
            event_kind: "reaction_damage".into(),
            active_actor: ctx.state.active_actor_index,
            hit_index: Some(hit_index),
            from_actor: Some(from_actor),
            to_actor: None,
            energy_change: None,
            energy_fanout: None,
            data,
        });
    }
}

// Reaction kills share defeat callbacks. Only a separate remaining-HP
// execute can trigger the owner's on_finish effects.
pub(super) fn on_target_defeated(
    ctx: &mut EventContext<'_>,
    owner: usize,
    target_index: usize,
) -> Result<(), String> {
    let mut callback = crate::runtime_api::CallbackContext {
        state: ctx.state,
        request: ctx.request,
        queue: ctx.queue,
        sequence: ctx.sequence,
        trace: ctx.trace,
    };
    crate::registry::on_party_target_defeated(&mut callback, owner, target_index)?;
    crate::characters::team::on_target_defeated(
        callback.request,
        callback.state,
        target_index,
        callback.trace,
    )?;
    for (config, actor) in callback
        .request
        .actors
        .iter()
        .zip(&mut callback.state.actors)
    {
        crate::registry::on_target_defeated(config, actor, callback.state.current_time_us)?;
    }
    crate::gear::on_target_defeated(&mut callback, owner, target_index)?;
    clear_target_statuses(&mut callback.state.buffs, target_index);
    Ok(())
}

pub(super) enum ReactionRoll {
    Fixed,
    Scorch {
        critical: bool,
        sample: Option<crate::rng::Sample>,
        alternate: Option<Result<ExactFraction, String>>,
    },
    Pending(Vec<ExactFraction>),
}

/// Exact reaction damage settled once against one living target, with
/// receipts and the shared death chain; never grants energy, Cycle or Break.
pub(super) fn settle_damage(
    ctx: &mut EventContext<'_>,
    target_index: usize,
    snapshot: &ReactionSnapshot,
    non_crit_damage: ExactFraction,
    metadata: &std::sync::Arc<ActionPacketMetadata>,
    trace_data: GameEventPayload,
    roll: ReactionRoll,
) -> Result<(), String> {
    let target = &ctx.state.targets[target_index];
    if target.hp_current == 0 {
        return Ok(());
    }
    let (target_hp_current, target_hp_max) = (target.hp_current, target.hp_max);
    let mut alternate_damage = None;
    let (critical, crit_sample, crit_rate, pending) = match roll {
        ReactionRoll::Fixed => (false, None, crate::formula::Ratio::zero(), None),
        ReactionRoll::Scorch {
            critical,
            sample,
            alternate,
        } => {
            alternate_damage = alternate;
            (
                critical,
                sample,
                crate::formula::Ratio {
                    numerator: 1,
                    denominator: 2,
                },
                None,
            )
        }
        ReactionRoll::Pending(amounts) => {
            (false, None, crate::formula::Ratio::zero(), Some(amounts))
        }
    };
    let crit_multiplier = if crit_rate.numerator == 0 {
        None
    } else {
        let bonus = super::scorch::live_crit_damage(ctx, snapshot.owner_index)?;
        Some(ExactFraction::new(1, 1)?.add(bonus)?)
    };
    let crit_damage = match crit_multiplier {
        Some(multiplier) => non_crit_damage.mul(multiplier)?,
        None => non_crit_damage,
    };
    let damage = if critical {
        crit_damage
    } else {
        non_crit_damage
    };
    let mut vitals = ntesim_core::state::VitalState::new(
        target_hp_current,
        target_hp_max,
        ntesim_core::state::ShieldOrder::OldestFirst,
    )
    .map_err(|error| format!("reaction target vitals: {error:?}"))?;
    let rounded = damage.round_u64()?;
    let outcome = vitals
        .damage(rounded)
        .map_err(|error| format!("reaction HP settlement: {error:?}"))?;
    ctx.state.targets[target_index].hp_current = vitals.hp();
    ctx.state.hits_settled = ctx
        .state
        .hits_settled
        .checked_add(1)
        .ok_or("reaction hit count overflow")?;
    ctx.state.add_rounded_damage(rounded)?;
    let (report_command_index, autonomous_event_index) = ctx
        .state
        .origins
        .identify(ctx.request, snapshot.command_index)?;
    let metadata_id = ctx.state.intern_action_packet_metadata(metadata)?;
    let parent_hit_index = ctx.hits.len();
    let zero = ExactFraction::new(0, 1)?;
    ctx.hits.push(
        SettledHit {
            parent_hit_index: None,
            autonomous_event_index,
            switch_origin: snapshot.switch_origin.clone(),
            command_index: report_command_index,
            time_us: ctx.state.current_time_us,
            actor_index: snapshot.owner_index,
            target_index,
            metadata_id,
            rounded_damage: rounded,
            applied_hp_loss: outcome.hp_lost,
        },
        metadata,
        || {
            use crate::simulation::hit_history::DamageRoll;
            Some(if let Some(alternate) = alternate_damage {
                use super::super::hit_history::{ResistanceSplit, VariantDraw};
                let split = ResistanceSplit::at(ctx.state, target_index)?;
                let normal = alternate.ok()?;
                let crit = normal.mul(crit_multiplier?).ok()?;
                DamageRoll::Variants {
                    damage: split
                        .amounts([non_crit_damage, crit_damage], [normal, crit])
                        .ok()?,
                    draw: VariantDraw::Scorch,
                    overcap: false,
                }
            } else if let Some(amounts) = pending {
                DamageRoll::Pending(amounts)
            } else if crit_rate.numerator == 0 {
                DamageRoll::Fixed
            } else {
                DamageRoll::Scorch {
                    damage: DamageRoll::alternatives(non_crit_damage, crit_damage)?,
                }
            })
        },
        || HitDetails {
            active_actor_index: ctx.state.active_actor_index,
            cast_instance: trace_data.nova_generation,
            damage_base_override: None,
            control_applications: Vec::new(),
            break_contribution: None,
            scaling_stat: super::super::NativeScalingStat::Atk,
            scaling_rate: crate::formula::Ratio::zero(),
            static_general_damage_bonus: zero,
            static_element_damage_bonus: zero,
            static_mental_damage_bonus: zero,
            non_crit_damage,
            crit_damage,
            crit_rate,
            critical,
            damage,
            crit_sample,
        },
    );
    crate::registry::observe_applied_hp(ctx.state, None, metadata, ctx.hits)?;
    trace_damage(
        ctx,
        parent_hit_index,
        snapshot.owner_index,
        Some(trace_data),
    );
    observe_hit(
        ctx,
        parent_hit_index,
        snapshot.command_index,
        metadata,
        damage,
        critical,
    )?;
    if outcome.died {
        on_target_defeated(ctx, snapshot.owner_index, target_index)?;
    } else if outcome.hp_lost > 0 {
        super::hexed::on_hp_damage(
            ctx,
            target_index,
            snapshot.owner_index,
            snapshot.command_index,
            None,
            outcome.hp_lost,
            &metadata.packet,
            parent_hit_index,
        )?;
    }
    Ok(())
}
