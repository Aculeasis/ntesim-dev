use super::super::reactions::stain_multiplier;
use super::*;
use crate::simulation::metadata::DamageElement;
use ntesim_core::buffs::dispatch::{BuffManager, CachedActorModifiers, DispatchError};
use ntesim_core::combat::exact::{
    ExactDirectDamageBreakdown, ExactDirectDamageRequest, evaluate_direct_damage,
};

pub(super) struct CalculatedHit {
    pub variants: Option<crate::simulation::hit_history::VariantDamage>,
    pub damage_base_override: Option<ExactFraction>,
    pub non_crit: ExactFraction,
    pub crit_damage: ExactFraction,
    pub crit_rate: crate::formula::Ratio,
    pub crit_eligible: bool,
    pub static_element_bonus: ExactFraction,
    pub static_mental_bonus: ExactFraction,
}

fn critical_parameters(
    ctx: &crate::runtime_api::DamageContext<'_>,
    packet: &crate::simulation::metadata::PacketMetadata,
    modifiers: &crate::runtime_api::HitModifiers,
) -> Result<(ExactFraction, ExactFraction), String> {
    let actor_config = ctx.config;
    let critical = ctx.into();
    let total_crit_bonus = crate::runtime_api::source_stats::crit_damage_bonus(
        &critical,
        &ctx.buff_stats,
        modifiers,
        packet
            .semantic_tags
            .contains(crate::characters::packet_semantics::DOT_DAMAGE_TAG),
    )?;
    let base_cr = ExactFraction::from_ratio(actor_config.static_stats.crit_rate)?.add(
        ExactFraction::from_ratio(
            ctx.buff_stats
                .get("crit_rate_bonus")
                .copied()
                .unwrap_or(crate::formula::Ratio::zero()),
        )?,
    )?;
    let kit_cr = crate::registry::crit_rate_bonus(&critical)?;
    let gear_cr = crate::gear::crit_rate_bonus(ctx.config, &ctx.buff_stats)?;
    let proposed_cr = match packet.fixed_crit_rate {
        Some(rate) => rate,
        None => base_cr
            .add(kit_cr)?
            .add(modifiers.crit_rate_bonus)?
            .add(gear_cr)?
            .add(super::super::reactions::remora_crit_rate_bonus(ctx)?)?,
    };
    Ok((total_crit_bonus, proposed_cr))
}

pub(crate) enum LiveBuffStats<'a> {
    Cached(CachedActorModifiers<'a>),
    Computed(Vec<(&'a str, crate::formula::Ratio)>),
}

impl LiveBuffStats<'_> {
    pub(crate) fn view(&self) -> crate::runtime_api::BuffStats<'_> {
        match self {
            Self::Cached(stats) => crate::runtime_api::BuffStats::Cached(stats.entries()),
            Self::Computed(stats) => crate::runtime_api::BuffStats::new(stats),
        }
    }
}

pub(crate) fn live_buff_stats<'a>(
    state: &crate::simulation::state::GameSimulatorState,
    actor_index: usize,
    buffs: &'a BuffManager,
) -> Result<LiveBuffStats<'a>, DispatchError> {
    if !buffs.has_actor_modifiers() {
        return Ok(LiveBuffStats::Computed(Vec::new()));
    }
    let active = state.active_actor_index;
    let now = state.mode_clock.relative_us();
    if state.actors.iter().all(|actor| actor.hp > 0)
        && let Some(stats) =
            buffs.cached_party_actor_modifiers(actor_index, active, now, state.actors.len())?
    {
        return Ok(LiveBuffStats::Cached(stats));
    }
    let living_sources = state
        .actors
        .iter()
        .enumerate()
        .filter_map(|(index, source)| (source.hp > 0).then_some(index))
        .collect();
    buffs
        .get_stat_modifiers_for_actor_with_living_sources_borrowed(
            actor_index,
            active,
            now,
            &living_sources,
        )
        .map(LiveBuffStats::Computed)
}

type DamageBonuses = (ExactFraction, ExactFraction, ExactFraction);

type DamageEntry = (ExactDirectDamageRequest, ExactDirectDamageBreakdown);

const DAMAGE_CACHE_SLOTS: usize = 128;
const EMPTY_DAMAGE_SLOT: u8 = u8::MAX;

#[derive(Debug)]
struct DamageCache {
    indices: [u8; DAMAGE_CACHE_SLOTS],
    entries: Vec<DamageEntry>,
}

impl Default for DamageCache {
    fn default() -> Self {
        Self {
            indices: [EMPTY_DAMAGE_SLOT; DAMAGE_CACHE_SLOTS],
            entries: Vec::new(),
        }
    }
}

#[derive(Debug)]
pub(crate) struct PreparedDamageBonuses {
    bonuses: [Result<DamageBonuses, String>; 14],
    damage: std::sync::Mutex<DamageCache>,
}

impl PreparedDamageBonuses {
    pub(crate) fn new(actor: &crate::simulation::GameActorConfig) -> Self {
        let descriptor = crate::registry::character_descriptor_by_id(&actor.character_id);
        let bonuses = std::array::from_fn(|index| {
            let descriptor = descriptor.as_ref().map_err(|error| (*error).clone())?;
            static_damage_bonuses(
                &actor.static_stats,
                DamageElement::ACTOR_ELEMENTS[index / 2],
                &descriptor.element,
                index % 2 == 1,
            )
        });
        Self {
            bonuses,
            damage: Default::default(),
        }
    }

    // Repeated packets and trials often have exactly the same inputs. Index
    // by a few varying terms but compare every field before reusing a result.
    // Live modifiers, crit draws and settlement stay outside the cache.
    fn evaluate(
        &self,
        inputs: &ExactDirectDamageRequest,
    ) -> Result<ExactDirectDamageBreakdown, String> {
        use std::hash::BuildHasher;
        let Ok(mut cache) = self.damage.try_lock() else {
            return evaluate_direct_damage(inputs);
        };
        let hash = ntesim_core::fast_hash::FxBuildHasher.hash_one((
            inputs.stat.numerator as u64,
            inputs.ratio.numerator as u64,
            inputs.damage_bonus.numerator as u64,
            inputs.crit_bonus.numerator as u64,
            inputs.resistance_reduction.numerator as u64,
        ));
        let slot = hash as usize % DAMAGE_CACHE_SLOTS;
        let index = cache.indices[slot];
        if let Some((key, value)) = cache.entries.get(usize::from(index))
            && key == inputs
        {
            return Ok(*value);
        }
        let result = evaluate_direct_damage(inputs)?;
        if index == EMPTY_DAMAGE_SLOT {
            let index = cache.entries.len();
            // Most actors use only a small fraction of the direct-mapped
            // slots. Keep the same replacement policy without allocating
            // a full request and breakdown for every empty slot.
            if index == cache.entries.capacity() {
                cache.entries.reserve_exact(4);
            }
            cache.entries.push((*inputs, result));
            cache.indices[slot] = index as u8;
        } else {
            cache.entries[usize::from(index)] = (*inputs, result);
        }
        Ok(result)
    }

    fn get(&self, element: Option<&DamageElement>, mental: bool) -> Result<DamageBonuses, String> {
        let index = element.map_or(0, DamageElement::actor_element_index) * 2 + usize::from(mental);
        self.bonuses[index].clone()
    }
}

fn static_damage_bonuses(
    stats: &crate::simulation::GameActorStaticStats,
    element: Option<&str>,
    actor_element: &str,
    mental: bool,
) -> Result<DamageBonuses, String> {
    let own_element_bonus = if element == Some(actor_element) {
        ExactFraction::from_ratio(stats.elemental_bonus)?
    } else {
        ExactFraction::new(0, 1)?
    };
    let element_bonus = element
        .and_then(|element| stats.elemental_bonuses.get(element))
        .copied()
        .map(ExactFraction::from_ratio)
        .transpose()?
        .unwrap_or(ExactFraction::new(0, 1)?)
        .add(own_element_bonus)?;
    let mental_bonus = if mental {
        ExactFraction::from_ratio(stats.mental_damage_bonus)?
    } else {
        ExactFraction::new(0, 1)?
    };
    let total = ExactFraction::from_ratio(stats.damage_bonus)?
        .add(element_bonus)?
        .add(mental_bonus)?;
    Ok((total, element_bonus, mental_bonus))
}

fn resistance_layers(
    ctx: &crate::runtime_api::DamageContext<'_>,
    key: Option<&str>,
    modifiers: &crate::runtime_api::HitModifiers,
) -> Result<ExactFraction, String> {
    let authored = ctx
        .config
        .static_stats
        .combat_modifiers
        .penetration(key.unwrap_or("PHYSICAL"))?;
    match key {
        Some(element) => crate::simulation::state::target_resistance_reduction(
            ctx.buffs,
            ctx.target_index,
            element,
        )?
        .add(modifiers.resistance_reduction)?
        .add(authored),
        None => modifiers.resistance_reduction.add(authored),
    }
}

fn element_damage_keys(element: Option<&str>) -> (Option<&'static str>, Option<&'static str>) {
    match element {
        Some("COSMOS") => (
            Some("ECharacterElementType::CHARACTER_ELEMENT_TYPE_COSMOS"),
            Some("damage_bonus:ECharacterElementType::CHARACTER_ELEMENT_TYPE_COSMOS"),
        ),
        Some("NATURE") => (
            Some("ECharacterElementType::CHARACTER_ELEMENT_TYPE_NATURE"),
            Some("damage_bonus:ECharacterElementType::CHARACTER_ELEMENT_TYPE_NATURE"),
        ),
        Some("CHAOS") => (
            Some("ECharacterElementType::CHARACTER_ELEMENT_TYPE_CHAOS"),
            Some("damage_bonus:ECharacterElementType::CHARACTER_ELEMENT_TYPE_CHAOS"),
        ),
        Some("INCANTATION") => (
            Some("ECharacterElementType::CHARACTER_ELEMENT_TYPE_INCANTATION"),
            Some("damage_bonus:ECharacterElementType::CHARACTER_ELEMENT_TYPE_INCANTATION"),
        ),
        Some("LAKSHANA") => (
            Some("ECharacterElementType::CHARACTER_ELEMENT_TYPE_LAKSHANA"),
            Some("damage_bonus:ECharacterElementType::CHARACTER_ELEMENT_TYPE_LAKSHANA"),
        ),
        Some("PSYCHE") => (
            Some("ECharacterElementType::CHARACTER_ELEMENT_TYPE_PSYCHE"),
            Some("damage_bonus:ECharacterElementType::CHARACTER_ELEMENT_TYPE_PSYCHE"),
        ),
        _ => (None, None),
    }
}

fn packet_bonuses(
    state: &crate::simulation::state::GameSimulatorState,
    actor_config: &crate::simulation::GameActorConfig,
    actor_index: usize,
    element: Option<&DamageElement>,
    packet_element_name: Option<&str>,
    mental: bool,
) -> Result<DamageBonuses, String> {
    if let Some(bonuses) = &state.damage_bonuses {
        return bonuses[actor_index].get(element, mental);
    }
    let descriptor = crate::registry::character_descriptor_by_id(&actor_config.character_id)?;
    static_damage_bonuses(
        &actor_config.static_stats,
        packet_element_name,
        &descriptor.element,
        mental,
    )
}

pub(super) fn evaluate(
    request: &crate::simulation::GameScenarioRequest,
    state: &crate::simulation::state::GameSimulatorState,
    delivery: &HitDelivery,
    speculative_buffs: &ntesim_core::buffs::dispatch::BuffManager,
    hits: &mut crate::simulation::hit_history::HitHistory,
) -> Result<CalculatedHit, String> {
    let HitIdentity {
        command_index,
        actor_index,
        target_index,
        ..
    } = delivery.identity;
    let ability_id = &delivery.ability_id;
    let damage_effect_id = &delivery.damage_effect_id;
    let atk_rate = delivery.atk_rate;
    let scaling_stat = delivery.scaling_stat;
    let metadata = &delivery.metadata;
    let actor_config = &request.actors[actor_index];
    let actor = &state.actors[actor_index];
    let target_count = state.living_target_count();
    let needs_owned_counts = crate::registry::reads_owned_status_counts(actor);
    let owned_status_counts_storage;
    let owned_status_counts = if needs_owned_counts {
        owned_status_counts_storage = crate::simulation::state::owned_status_counts(
            speculative_buffs,
            &state.targets,
            actor_index,
        );
        &owned_status_counts_storage
    } else {
        static EMPTY_STATUS_COUNTS: std::collections::BTreeMap<String, usize> =
            std::collections::BTreeMap::new();
        &EMPTY_STATUS_COUNTS
    };
    let target = &state.targets[target_index];

    let stats = live_buff_stats(state, actor_index, speculative_buffs)
        .map_err(|error| format!("buff query failed: {error:?}"))?;
    let buff_stats = stats.view();
    let buff_stat = |key: &str| {
        buff_stats
            .get(key)
            .copied()
            .map(ExactFraction::from_ratio)
            .unwrap_or_else(|| ExactFraction::new(0, 1))
    };
    let team_def_ignore = buff_stat("def_ignore")?;
    let mut rate_exact = ExactFraction::from_ratio(atk_rate)?;
    let packet_element_name = metadata
        .packet
        .element
        .as_ref()
        .and_then(crate::simulation::metadata::DamageElement::actor_element_name);
    let mental = metadata.packet.damage_kind == ntesim_core::combat::DamageKind::Mental;
    let (static_bonus, static_element_bonus, static_mental_bonus) = packet_bonuses(
        state,
        actor_config,
        actor_index,
        metadata.packet.element.as_ref(),
        packet_element_name,
        mental,
    )?;
    let mut modifiers = crate::runtime_api::HitModifiers::new(static_bonus)?;
    let authored_bonus = actor_config
        .static_stats
        .combat_modifiers
        .damage_bonus(&metadata.packet)?;
    modifiers.damage_bonus = modifiers.damage_bonus.add(authored_bonus)?;
    if mental {
        modifiers = modifiers.add_damage(buff_stat("mental_damage_bonus")?)?;
    }
    let (res_key, dmg_elem_key) = element_damage_keys(packet_element_name);
    let res_key = match metadata.packet.damage_kind {
        ntesim_core::combat::DamageKind::Mental => Some("MENTAL"),
        _ if metadata.packet.element
            == Some(crate::simulation::metadata::DamageElement::Physical) =>
        {
            Some("PHYSICAL")
        }
        _ => res_key,
    };
    let config = &request.targets[target_index];
    let target_resistance = if mental {
        config.mental_resistance()
    } else {
        packet_element_name
            .and_then(|element| config.elemental_resistances.get(element))
            .copied()
            .unwrap_or(target.resistance)
    };
    let before_team = modifiers.damage_bonus;
    crate::characters::team::combat_modifiers(
        request,
        state,
        target_count,
        Some(&metadata.packet),
        &mut modifiers,
    )?;

    let team_has_three_elements = state.team_has_three_elements()?;

    let damage_ctx = crate::runtime_api::DamageContext {
        foreign_dot_stacks: crate::registry::attached_dot_stacks(
            state,
            target_index,
            state.current_time_us,
        )?,
        packet_group_id: metadata.binding.energy_group_id.as_deref(),
        command_index,
        config: actor_config,
        ability_id,
        action_metadata: &metadata.action,
        target,
        actor,
        world_time_us: state.mode_clock.relative_us(),
        time_us: state.current_time_us,
        damage_effect_id,
        actor_index,
        active_actor_index: state.active_actor_index,
        target_count,
        target_index,
        buffs: speculative_buffs,
        buff_stats,
        owned_status_counts,
        team_has_three_elements,
    };
    let before_owner = modifiers.damage_bonus;
    modifiers = crate::registry::damage_bonus(&damage_ctx, modifiers)?;
    if let Some(damage) = modifiers.resolved_damage {
        return Ok(CalculatedHit {
            variants: None,
            damage_base_override: None,
            non_crit: damage,
            crit_damage: damage,
            crit_rate: crate::formula::Ratio::zero(),
            crit_eligible: false,
            static_element_bonus,
            static_mental_bonus,
        });
    }
    let before_gear = modifiers.damage_bonus;
    modifiers = crate::gear::damage_bonus(&damage_ctx, &metadata.packet, modifiers)?;
    let after_gear = modifiers.damage_bonus;
    if metadata
        .packet
        .semantic_tags
        .contains(crate::characters::packet_semantics::FOLLOW_UP_DAMAGE_TAG)
        && super::super::reactions::hexed::is_hexed_active(
            speculative_buffs,
            target_index,
            state.mode_clock.relative_us(),
        )?
        && let Some(hexed) = crate::registry::hexed_modifiers(request, state)
    {
        modifiers = modifiers.add_damage(hexed.followup_damage_bonus)?;
    }
    if metadata
        .packet
        .semantic_tags
        .contains(crate::characters::packet_semantics::DOT_DAMAGE_TAG)
        && let Some(dot_bonus) =
            crate::characters::team::dot_final_bonus(request, state, target_index)?
    {
        modifiers = modifiers.add_final(dot_bonus)?;
    }
    let before_buffs = modifiers.damage_bonus;
    modifiers = modifiers.add_damage(buff_stat("damage_bonus")?)?;
    if let Some(key) = dmg_elem_key {
        modifiers = modifiers.add_damage(buff_stat(key)?)?;
    }

    if matches!(
        scaling_stat,
        crate::simulation::NativeScalingStat::Mixed { .. }
    ) && (!modifiers.ratio_add.is_zero() || !modifiers.ratio_modify.is_zero())
    {
        return Err(
            "mixed packet coefficient changes require an owner-selected scaling term".into(),
        );
    }
    rate_exact = rate_exact
        .mul(ExactFraction::new(1, 1)?.add(modifiers.ratio_modify)?)?
        .add(modifiers.ratio_add)?;
    let packet_stat = if let Some(base) = modifiers.damage_base_override {
        // The native coefficient remains provenance, never a second scaling
        // term for a resource-derived replacement base.
        rate_exact = ExactFraction::new(1, 1)?;
        base
    } else {
        super::scaling::packet_stat(&damage_ctx, scaling_stat, &modifiers)?
    };

    let ability_def_ignore =
        crate::registry::defense_ignore(&damage_ctx.source())?.add(modifiers.defense_ignore)?;
    let total_def_ignore =
        crate::runtime_api::aggregate_defense_ignore(ability_def_ignore, team_def_ignore)?;
    let (total_crit_bonus, proposed_cr) =
        critical_parameters(&damage_ctx, &metadata.packet, &modifiers)?;
    let inputs = ExactDirectDamageRequest {
        kind: metadata.packet.damage_kind,
        attacker_level: actor_config.character_level,
        stat: packet_stat,
        ratio: rate_exact,
        damage_bonus: modifiers.damage_bonus,
        target_defense: crate::runtime_api::target_defense(
            speculative_buffs,
            target,
            target_index,
            state.mode_clock.relative_us(),
        )?,
        defense_shred: ExactFraction::new(0, 1)?,
        defense_ignore: total_def_ignore,
        target_resistance: ExactFraction::from_ratio(target_resistance)?,
        resistance_reduction: resistance_layers(&damage_ctx, res_key, &modifiers)?,
        final_multiplier: ExactFraction::new(1, 1)?.add(modifiers.final_bonus)?,
        special_multiplier: stain_multiplier(&damage_ctx, &metadata.packet)?,
        crit_bonus: total_crit_bonus,
    };
    let breakdown = match &state.damage_bonuses {
        Some(actors) => actors[actor_index].evaluate(&inputs)?,
        None => evaluate_direct_damage(&inputs)?,
    };
    let variants = hits.group.as_ref().and_then(|_| {
        use crate::simulation::hit_history::{ResistanceSplit, checked_pair};
        // Chiz and Temperance use disjoint grouping eligibility. Re-evaluate
        // variable inputs before rounding, with the primary's exact formula.
        if modifiers.damage_base_override.is_some()
            && let Some(bases) = actor.character.companion_damage_bases(
                command_index,
                damage_effect_id,
                damage_ctx.packet_group_id,
            )
        {
            return Some(
                bases
                    .iter()
                    .map(|&base| {
                        let stat = ExactFraction::new(base, 1)?;
                        let result =
                            evaluate_direct_damage(&ExactDirectDamageRequest { stat, ..inputs })?;
                        checked_pair(breakdown.non_crit, [result.non_crit, result.critical])
                    })
                    .collect(),
            );
        }
        res_key?;
        let split = ResistanceSplit::at(state, target_index)?;
        Some((|| {
            let other = evaluate_direct_damage(&ExactDirectDamageRequest {
                resistance_reduction: split.alternate(inputs.resistance_reduction)?,
                ..inputs
            })?;
            split.amounts(
                [breakdown.non_crit, breakdown.critical],
                [other.non_crit, other.critical],
            )
        })())
    });
    let index = hits.len();
    if let Some(calculations) = &mut hits.calculations {
        // Break, reactions and owner-resolved damage can intervene between direct hits.
        calculations.resize_with(index, || None);
        calculations.push(Some(Box::new(
            crate::simulation::DamageCalculation::capture(
                &inputs,
                &breakdown,
                modifiers.damage_base_override.is_some(),
                [
                    static_bonus,
                    authored_bonus,
                    before_team,
                    before_owner,
                    before_gear,
                    after_gear,
                    before_buffs,
                ],
            )?,
        )));
    }
    let non_crit = breakdown.non_crit;
    let crit_damage = breakdown.critical;
    let total_cr = if breakdown.crit_eligible {
        proposed_cr
    } else {
        ExactFraction::new(0, 1)?
    };
    let rate = ntesim_core::formula::Ratio {
        numerator: u64::try_from(total_cr.numerator)
            .map_err(|_| "crit-rate numerator exceeds supported u64 range")?,
        denominator: u64::try_from(total_cr.denominator)
            .map_err(|_| "crit-rate denominator exceeds supported u64 range")?,
    };
    Ok(CalculatedHit {
        variants,
        damage_base_override: modifiers.damage_base_override,
        non_crit,
        crit_damage,
        crit_rate: rate,
        crit_eligible: breakdown.crit_eligible,
        static_element_bonus,
        static_mental_bonus,
    })
}

pub(super) struct RolledHit {
    pub uses_actor_rate: bool,
    pub critical: bool,
    pub sampled: bool,
    pub crit_sample: Option<crate::rng::Sample>,
    pub damage: ExactFraction,
}

pub(super) fn roll(
    ctx: &mut EventContext<'_>,
    delivery: &HitDelivery,
    calculated: &CalculatedHit,
) -> Result<RolledHit, String> {
    let request = ctx.request;
    let actor_config = &request.actors[delivery.identity.actor_index];
    let damage_effect_id = &delivery.damage_effect_id;
    let rng = &mut *ctx.rng;
    let rate = calculated.crit_rate;
    let eligible = calculated.crit_eligible
        && request
            .stochastic_crit
            .as_ref()
            .is_some_and(|policy| policy.allows(&actor_config.character_id, damage_effect_id));
    let mut crit_sample = None;
    let mut sampled = false;
    let critical = if !eligible || rate.numerator == 0 {
        false
    } else if rate.numerator >= rate.denominator {
        true
    } else {
        sampled = true;
        let rng = rng.as_mut().ok_or("research RNG missing")?;
        let stream = &actor_config.character_id;
        let value = if ctx.state.record_detail {
            let sample = rng.uniform(stream, rate.denominator)?;
            let value = sample.value;
            crit_sample = Some(sample);
            value
        } else {
            rng.uniform_value(stream, rate.denominator)?
        };
        value < rate.numerator
    };
    let damage_exact = if critical {
        calculated.crit_damage
    } else {
        calculated.non_crit
    };
    Ok(RolledHit {
        uses_actor_rate: eligible && delivery.metadata.packet.fixed_crit_rate.is_none(),
        critical,
        sampled,
        crit_sample,
        damage: damage_exact,
    })
}

#[test]
fn cached_damage_checks_the_entire_request_even_with_the_same_slot() {
    let actor = &crate::simulation::tests::research_request().actors[0];
    let prepared = PreparedDamageBonuses::new(actor);
    let one = ExactFraction::new(1, 1).unwrap();
    let zero = ExactFraction::default();
    let mut inputs = ExactDirectDamageRequest {
        kind: ntesim_core::combat::DamageKind::Elemental,
        attacker_level: 80,
        stat: ExactFraction::new(1000, 1).unwrap(),
        ratio: one,
        damage_bonus: zero,
        target_defense: zero,
        defense_shred: zero,
        defense_ignore: zero,
        target_resistance: zero,
        resistance_reduction: zero,
        final_multiplier: one,
        special_multiplier: one,
        crit_bonus: one,
    };
    for defense in [0, 0, 1080, 0] {
        inputs.target_defense = ExactFraction::new(defense, 1).unwrap();
        assert_eq!(prepared.evaluate(&inputs), evaluate_direct_damage(&inputs));
    }
    {
        let cache = prepared.damage.lock().unwrap();
        assert_eq!(cache.entries.len(), 1);
        assert_eq!(cache.entries.capacity(), 4);
    }
    inputs.ratio.denominator = 0;
    assert!(prepared.evaluate(&inputs).is_err());
    assert_eq!(prepared.damage.lock().unwrap().entries.len(), 1);
    inputs.ratio.denominator = 1;
    // Fill and replace every slot, including the largest valid entry index.
    for stat in 1..=2048 {
        inputs.stat = ExactFraction::new(stat, 1).unwrap();
        assert_eq!(prepared.evaluate(&inputs), evaluate_direct_damage(&inputs));
    }
    let cache = prepared.damage.lock().unwrap();
    assert_eq!(cache.entries.len(), DAMAGE_CACHE_SLOTS);
    assert_eq!(cache.entries.capacity(), DAMAGE_CACHE_SLOTS);
}
