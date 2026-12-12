use super::{
    ExactFraction, GameActorConfig, GameEnergyFanoutReceipt, GameEnergyFanoutRecipient,
    GameEnergyGrantReceipt, GameEnergyReceipt, GameEnergySource, GameEventReceipt,
    GameScenarioRequest, OrdinaryHitEnergyBasis, metadata::ActionPacketMetadata,
    state::ActorRuntime,
};

mod relations;

pub(crate) struct EnergySnapshot {
    current: u64,
    granted: u64,
    overflow: u64,
    charge_remainder: ExactFraction,
}

impl EnergySnapshot {
    pub(crate) fn capture(actor: &ActorRuntime) -> Self {
        Self {
            current: actor.energy.current(),
            granted: actor.granted_energy,
            overflow: actor.overflow_energy,
            charge_remainder: actor.charge_remainder,
        }
    }

    pub(crate) fn receipt(
        self,
        actor: &ActorRuntime,
        source: GameEnergySource,
        source_actor_index: usize,
        recipient_actor_index: usize,
        charge_basis: Option<ExactFraction>,
    ) -> Result<GameEnergyReceipt, String> {
        let gross = actor
            .granted_energy
            .checked_sub(self.granted)
            .ok_or("energy receipt grant counter decreased")?;
        let overflow = actor
            .overflow_energy
            .checked_sub(self.overflow)
            .ok_or("energy receipt overflow counter decreased")?;
        let retained = actor
            .energy
            .current()
            .checked_sub(self.current)
            .ok_or("energy receipt pool decreased during grant")?;
        if retained.checked_add(overflow) != Some(gross) {
            return Err("energy receipt does not conserve gross grant".into());
        }
        Ok(GameEnergyReceipt::Grant(GameEnergyGrantReceipt {
            source,
            source_actor_index,
            recipient_actor_index,
            energy_before: self.current,
            gross,
            retained,
            overflow,
            energy_after: actor.energy.current(),
            charge_remainder_before: (!self.charge_remainder.is_zero())
                .then_some(self.charge_remainder),
            charge_remainder_after: (!actor.charge_remainder.is_zero())
                .then_some(actor.charge_remainder),
            charge_basis,
            hit_basis: None,
        }))
    }
}

pub(crate) fn notify_active_actor_energy_gain(
    ctx: &mut crate::runtime_api::CallbackContext<'_>,
    recipient: usize,
    positive_grant: bool,
) -> Result<(), String> {
    if positive_grant
        && recipient == ctx.state.active_actor_index
        && ctx.state.actors[recipient].hp > 0
    {
        #[cfg(test)]
        {
            ctx.state.active_actor_energy_gain_observations = ctx
                .state
                .active_actor_energy_gain_observations
                .saturating_add(1);
        }
        crate::registry::on_active_actor_energy_gain(ctx, recipient)?;
    }
    Ok(())
}

// Common teams fit inline. Longer rosters keep the same recipient order.
struct GrantBuffer {
    inline: [Option<GameEnergyGrantReceipt>; 4],
    filled: usize,
    overflow: Vec<GameEnergyGrantReceipt>,
}

impl GrantBuffer {
    fn new(recipients: usize) -> Self {
        Self {
            inline: [None, None, None, None],
            filled: 0,
            overflow: Vec::with_capacity(recipients.saturating_sub(4)),
        }
    }

    fn push(&mut self, grant: GameEnergyGrantReceipt) {
        if let Some(slot) = self.inline.get_mut(self.filled) {
            *slot = Some(grant);
            self.filled += 1;
        } else {
            self.overflow.push(grant);
        }
    }

    fn len(&self) -> usize {
        self.filled + self.overflow.len()
    }

    fn into_grants(self) -> impl Iterator<Item = GameEnergyGrantReceipt> {
        self.inline
            .into_iter()
            .take(self.filled)
            .flatten()
            .chain(self.overflow)
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn ordinary_hit_grants(
    request: &GameScenarioRequest,
    actor_configs: &[GameActorConfig],
    actors: &mut [ActorRuntime],
    active_actor_index: usize,
    command_index: usize,
    hit_index: usize,
    actor_index: usize,
    target_index: usize,
    aim_target: usize,
    applied_hp_loss: u64,
    resource_multiplier: u32,
    metadata: &ActionPacketMetadata,
    trace: &mut crate::simulation::GameTrace,
    time_us: u64,
) -> Result<bool, String> {
    let Some(kit) = crate::registry::lookup_kit(&actor_configs[actor_index].character_id) else {
        return Ok(false);
    };
    let owner = kit.hit_energy();
    let charged_partner = crate::registry::support_charge_actor(
        &actor_configs[actor_index],
        actors,
        actor_index,
        command_index,
        &metadata.packet,
    )?;
    let direct_packet_policy = crate::registry::owned_direct_packet_energy(
        kit,
        &metadata.action.ability_id,
        &metadata.packet.damage_effect_id,
    );
    let energy_group = metadata.binding.energy_group_id.as_deref();
    if (target_index != aim_target && energy_group.is_none())
        || energy_group.is_some_and(|id| actors[actor_index].packet_energy_groups.contains(id))
        || (applied_hp_loss == 0
            && !direct_packet_policy.is_some_and(|policy| {
                policy.trigger == crate::runtime_api::PacketEnergyTrigger::EffectApplication
            }))
        || (kit.unmodeled_packet_energy(
            &metadata.action.ability_id,
            &metadata.packet.damage_effect_id,
        ) && direct_packet_policy.is_none())
        || (!owner
            .abilities
            .contains(&metadata.action.ability_id.as_str())
            && direct_packet_policy.is_none()
            && charged_partner.is_none())
        || !matches!(
            metadata.binding.kind,
            super::metadata::ActionPacketBindingKind::NativeDirect
                | super::metadata::ActionPacketBindingKind::OwnerChild
        )
    {
        return Ok(false);
    }

    let charge_owner = charged_partner.unwrap_or(actor_index);
    let charge_effect = if let Some(partner) = charged_partner {
        let character = &actor_configs[partner].character_id;
        let support = super::talents::qte_ability(character)?;
        crate::registry::primary_packet(character, support)
            .or_else(|| ntesim_data::native_damage::first_charging_support_packet(support))
            .ok_or_else(|| format!("{character} has no native Support charge packet"))?
    } else {
        &metadata.packet.damage_effect_id
    };
    let native_charge = ntesim_data::native_damage::charge_add(
        &request.content_id,
        ntesim_data::skill_levels::frozen::tables(),
        charge_effect,
    )?
    .ok_or_else(|| {
        format!(
            "native {} packet {} has no ChargeAdd scalar",
            owner.display_name, metadata.packet.damage_effect_id
        )
    })?;
    let mut base = crate::simulation::native_fraction(native_charge)?;
    if base.is_zero() {
        return Ok(false);
    }
    if resource_multiplier != 1 {
        base = base.mul(ExactFraction::new(resource_multiplier.into(), 1)?)?;
    }

    let source_element = actor_element(&actor_configs[charge_owner].character_id)?;
    let event_kind = if let Some(policy) = direct_packet_policy {
        policy.event_kind
    } else {
        owner.event_kind
    };
    let mut active_gained = false;
    let mut grants = GrantBuffer::new(actors.len());
    for recipient_index in 0..actors.len() {
        if actors[recipient_index].hp == 0 || !actors[recipient_index].accepts_shared_energy() {
            continue;
        }
        let coefficient = if recipient_index == charge_owner {
            relations::DISTRIBUTION.owner
        } else {
            let recipient_element = actor_element(&actor_configs[recipient_index].character_id)?;
            relations::peer(source_element, recipient_element)
        };
        let gross = base.mul(coefficient)?;
        if recipient_index == active_actor_index && !gross.is_zero() {
            active_gained = true;
        }
        let snapshot = EnergySnapshot::capture(&actors[recipient_index]);
        actors[recipient_index].grant_fractional_energy(gross)?;
        let receipt = snapshot.receipt(
            &actors[recipient_index],
            owner.source,
            charge_owner,
            recipient_index,
            Some(gross),
        )?;
        if let GameEnergyReceipt::Grant(mut grant) = receipt {
            grant.hit_basis = Some(OrdinaryHitEnergyBasis {
                base,
                distribution: coefficient,
            });
            grants.push(grant);
        }
    }
    let grant_count = grants.len();
    let mut grants = grants.into_grants();
    if grant_count == 1 {
        let grant = grants.next().expect("single grant");
        trace.push(GameEventReceipt {
            time_us,
            phase: "HitDelivery".into(),
            event_kind: event_kind.into(),
            active_actor: active_actor_index,
            hit_index: Some(hit_index),
            from_actor: Some(charge_owner),
            to_actor: Some(grant.recipient_actor_index),
            energy_change: Some(GameEnergyReceipt::Grant(grant)),
            energy_fanout: None,
            data: None,
        });
    } else if grant_count > 1 {
        let mut recipients = Vec::with_capacity(grant_count);
        let push_grant = |recipients: &mut Vec<GameEnergyFanoutRecipient>,
                          grant: GameEnergyGrantReceipt| {
            recipients.push(GameEnergyFanoutRecipient {
                recipient_actor_index: grant.recipient_actor_index,
                distribution: grant.hit_basis.map(|basis| basis.distribution),
                energy_before: grant.energy_before,
                gross: grant.gross,
                retained: grant.retained,
                overflow: grant.overflow,
                energy_after: grant.energy_after,
                charge_remainder_before: grant.charge_remainder_before,
                charge_remainder_after: grant.charge_remainder_after,
                charge_basis: grant.charge_basis,
            });
        };
        for grant in grants {
            push_grant(&mut recipients, grant);
        }
        trace.push(GameEventReceipt {
            time_us,
            phase: "HitDelivery".into(),
            event_kind: event_kind.into(),
            active_actor: active_actor_index,
            hit_index: Some(hit_index),
            from_actor: Some(charge_owner),
            to_actor: None,
            energy_change: None,
            energy_fanout: Some(GameEnergyFanoutReceipt {
                source: owner.source,
                source_actor_index: charge_owner,
                base: Some(base),
                recipients,
            }),
            data: None,
        });
    }
    if let Some(group) = energy_group {
        actors[actor_index]
            .packet_energy_groups
            .insert(group.to_owned());
    }
    Ok(active_gained)
}

fn actor_element(character_id: &str) -> Result<ntesim_data::character::Element, String> {
    Ok(ntesim_data::character::definition(character_id)?.element)
}
