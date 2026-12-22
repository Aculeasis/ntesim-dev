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

    // Fractional grants can increase carry without adding a whole unit.
    // Carry still settles at capacity, but then it cannot count as a gain.
    pub(super) fn gained(&self, actor: &ActorRuntime) -> bool {
        actor.energy.current() > self.current
            || (self.current < actor.energy.capacity()
                && actor.charge_remainder != self.charge_remainder)
    }

    pub(crate) fn notify_gain(
        self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        recipient: usize,
    ) -> Result<(), String> {
        notify_active_actor_energy_gain(ctx, recipient, self.gained(&ctx.state.actors[recipient]))
    }

    #[inline]
    fn amounts(&self, actor: &ActorRuntime) -> Result<(u64, u64, u64), String> {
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
        Ok((gross, retained, overflow))
    }

    #[inline]
    pub(crate) fn receipt(
        &self,
        actor: &ActorRuntime,
        source: GameEnergySource,
        source_actor_index: usize,
        recipient_actor_index: usize,
        charge_basis: Option<ExactFraction>,
    ) -> Result<GameEnergyReceipt, String> {
        let (gross, retained, overflow) = self.amounts(actor)?;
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
    gained: bool,
) -> Result<(), String> {
    if gained && recipient == ctx.state.active_actor_index && ctx.state.actors[recipient].hp > 0 {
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

fn fanout_recipient(grant: GameEnergyGrantReceipt) -> GameEnergyFanoutRecipient {
    GameEnergyFanoutRecipient {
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
    let Some(kit) = actors[actor_index].character.kit() else {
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
        let config = &actor_configs[partner];
        let character = &config.character_id;
        let support = super::talents::qte_ability(character)?;
        actors[partner]
            .character
            .kit()
            .and_then(|kit| kit.configured_primary_packet(config, support))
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
    let mut base = crate::simulation::native_fraction(native_charge);
    if base.is_zero() {
        return Ok(false);
    }
    if resource_multiplier != 1 {
        base = base.mul(ExactFraction::new(resource_multiplier.into(), 1)?)?;
    }

    let source_element = actors[charge_owner].element.clone()?;
    let event_kind = if let Some(policy) = direct_packet_policy {
        policy.event_kind
    } else {
        owner.event_kind
    };
    let mut active_gained = false;
    let party_size = actors.len();
    let mut single = None;
    let mut recipients = Vec::new();
    for (recipient_index, recipient) in actors.iter_mut().enumerate() {
        if recipient.hp == 0 || !recipient.character.accepts_shared_energy() {
            continue;
        }
        let coefficient = if recipient_index == charge_owner {
            relations::DISTRIBUTION.owner
        } else {
            relations::peer(source_element, recipient.element.clone()?)
        };
        let gross = base.mul(coefficient)?;
        let snapshot = EnergySnapshot::capture(recipient);
        recipient.grant_fractional_energy(gross)?;
        if recipient_index == active_actor_index {
            active_gained = snapshot.gained(recipient);
        }
        if !trace.detailed() {
            let (gross, retained, overflow) = snapshot.amounts(recipient)?;
            trace.record_grant(super::trace::BatchGrant {
                kind: event_kind.into(),
                recipient_actor_index: recipient_index,
                source: owner.source,
                gross,
                retained,
                overflow,
            });
            continue;
        }
        let receipt = snapshot.receipt(
            recipient,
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
            // Keep the first grant inline until there is a second recipient.
            if let Some(first) = single.take() {
                recipients.reserve_exact(party_size);
                recipients.push(fanout_recipient(first));
            } else if recipients.is_empty() {
                single = Some(grant);
                continue;
            }
            recipients.push(fanout_recipient(grant));
        }
    }
    if let Some(grant) = single {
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
    } else if !recipients.is_empty() {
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
