use super::{
    ExactFraction, GameActorConfig, GameEnergyFanoutReceipt, GameEnergyFanoutRecipient,
    GameEnergyGrantReceipt, GameEnergyReceipt, GameEnergySource, GameEventReceipt,
    GameScenarioRequest, OrdinaryHitEnergyBasis, metadata::ActionPacketMetadata,
    state::ActorRuntime,
};
use crate::runtime_api::DirectPacketEnergyPolicy;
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

pub(crate) struct OrdinaryHitEnergyOwner {
    character_id: &'static str,
    display_name: &'static str,
    abilities: &'static [&'static str],
    source: GameEnergySource,
    event_kind: &'static str,
}

pub(crate) const ORDINARY_HIT_ENERGY_OWNERS: &[OrdinaryHitEnergyOwner] = &[
    OrdinaryHitEnergyOwner {
        character_id: "character:1076",
        display_name: "Shinku",
        abilities: &["GA_Shinku_Melee", "GA_Shinku_Skill"],
        source: GameEnergySource::ShinkuHit,
        event_kind: "shinku_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1004",
        display_name: "Lacrimosa",
        abilities: &[
            "GA_Lacrimosa_Melee",
            "GA_Lacrimosa_Skill",
            "GA_Lacrimosa_AirAttack",
            "GA_Lacrimosa_ExtremEvadeAtk",
        ],
        source: GameEnergySource::LacrimosaHit,
        event_kind: "lacrimosa_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1033",
        display_name: "Adler",
        abilities: &["GA_Adler_Melee", "GA_Adler_Skill"],
        source: GameEnergySource::AdlerHit,
        event_kind: "adler_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1019",
        display_name: "Mint",
        abilities: &["GA_Mint019_Melee", "GA_Mint019_Skill"],
        source: GameEnergySource::MintHit,
        event_kind: "mint_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1003",
        display_name: "Sakiri",
        abilities: &["GA_Sagiri_Melee", "GA_Sagiri_Skill"],
        source: GameEnergySource::SakiriHit,
        event_kind: "sakiri_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1046",
        display_name: "Zero",
        abilities: &["GA_Female046_Melee", "GA_Female046_Skill"],
        source: GameEnergySource::ZeroHit,
        event_kind: "zero_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1075",
        display_name: "Iroi",
        abilities: &["GA_Oneiroi_Melee", "GA_Oneiroi_Skill"],
        source: GameEnergySource::IroiHit,
        event_kind: "iroi_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1010",
        display_name: "Nanally",
        abilities: &["GA_Nanally_Melee", "GA_Nanally_Skill"],
        source: GameEnergySource::NanallyHit,
        event_kind: "nanally_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1071",
        display_name: "Chaos",
        abilities: &["GA_Chaos071_Melee", "GA_Chaos071_Skill"],
        source: GameEnergySource::ChaosHit,
        event_kind: "chaos_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1021",
        display_name: "Edgar",
        abilities: &["GA_Edgar_Melee", "GA_Edgar_Skill"],
        source: GameEnergySource::EdgarHit,
        event_kind: "edgar_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1052",
        display_name: "Hotori",
        abilities: &["GA_Jin_Melee", "GA_Jin_Skill"],
        source: GameEnergySource::HotoriHit,
        event_kind: "hotori_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1054",
        display_name: "Daffodil",
        abilities: &["GA_Daffodill_Melee", "GA_Daffodill_Skill"],
        source: GameEnergySource::DaffodilHit,
        event_kind: "daffodil_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1072",
        display_name: "Linko",
        abilities: &[
            "GA_Radio072_Melee",
            "GA_Radio072_Skill",
            "GA_Radio072_AirAttack",
            "GA_Radio072_PerfectEvade",
        ],
        source: GameEnergySource::LinkoHit,
        event_kind: "linko_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1008",
        display_name: "Skia",
        abilities: &["GA_Skia_Melee", "GA_Skia_Skill"],
        source: GameEnergySource::SkiaHit,
        event_kind: "skia_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1025",
        display_name: "Hathor",
        abilities: &["GA_Hathor_Melee", "GA_Hathor_Skill"],
        source: GameEnergySource::HathorHit,
        event_kind: "hathor_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1042",
        display_name: "Blackbird",
        abilities: &[
            "GA_BlackBird_Melee",
            "GA_BlackBird_Skill",
            "GA_BlackBird_Evolve_Melee",
            "GA_BlackBird_Evolve_Skill",
        ],
        source: GameEnergySource::BlackbirdHit,
        event_kind: "blackbird_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1070",
        display_name: "Aurelia",
        abilities: &["GA_Mitsuki_Melee", "GA_Mitsuki_Skill"],
        source: GameEnergySource::AureliaHit,
        event_kind: "aurelia_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1020",
        display_name: "Haniel",
        abilities: &["GA_Haniel_Melee", "GA_Haniel_Skill"],
        source: GameEnergySource::HanielHit,
        event_kind: "haniel_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1055",
        display_name: "Jiuyuan",
        abilities: &["GA_Kuhara_Melee", "GA_Kuhara_Skill"],
        source: GameEnergySource::JiuyuanHit,
        event_kind: "jiuyuan_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1023",
        display_name: "Baicang",
        abilities: &["GA_Cang_Melee", "GA_Cang_Skill"],
        source: GameEnergySource::BaicangHit,
        event_kind: "baicang_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1039",
        display_name: "Fadia",
        abilities: &["GA_Fadia_Melee"],
        source: GameEnergySource::FadiaHit,
        event_kind: "fadia_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1036",
        display_name: "Zankou",
        abilities: &["GA_Zankou_Melee"],
        source: GameEnergySource::ZankouHit,
        event_kind: "zankou_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1073",
        display_name: "Chiz",
        abilities: &["GA_Chiichan073_Melee"],
        source: GameEnergySource::ChizHit,
        event_kind: "chiz_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1057",
        display_name: "Akane Rin",
        abilities: &["GA_Akane_Melee", "GA_Akane_Skill"],
        source: GameEnergySource::AkaneHit,
        event_kind: "akane_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1090",
        display_name: "Elyms",
        abilities: &[
            "GA_Elyms_Melee",
            "GA_Elyms_Skill",
            "GA_Elyms_UltraSkill",
            "GA_Elyms_UltraSkillB",
        ],
        source: GameEnergySource::ElymsHit,
        event_kind: "elyms_ordinary_hit_energy_grant",
    },
    OrdinaryHitEnergyOwner {
        character_id: "character:1074",
        display_name: "Exe",
        abilities: &[
            "GA_Exe_Melee",
            "GA_Exe_Skill",
            "GA_Exe_UltraSkill",
            "GA_Exe_QTE",
        ],
        source: GameEnergySource::ExeHit,
        event_kind: "exe_ordinary_hit_energy_grant",
    },
];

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
    let owner = match ORDINARY_HIT_ENERGY_OWNERS
        .iter()
        .find(|owner| actor_configs[actor_index].character_id == owner.character_id)
    {
        Some(owner) => owner,
        None => return Ok(false),
    };
    let charged_partner = crate::registry::support_charge_actor(
        &actor_configs[actor_index],
        actors,
        actor_index,
        command_index,
        &metadata.packet,
    )?;
    let direct_packet_policy = direct_packet_energy_policy(
        request,
        &actor_configs[actor_index].character_id,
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
        || (direct_packet_energy_is_unmodeled(
            &actor_configs[actor_index].character_id,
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
    let mut base = ExactFraction::new(native_charge.numerator(), native_charge.denominator())?;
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
    let mut stack_grants: [Option<GameEnergyGrantReceipt>; 4] = [None, None, None, None];
    let mut heap_grants: Vec<GameEnergyGrantReceipt> = Vec::new();
    let use_stack = actors.len() <= stack_grants.len();
    let mut grant_count = 0usize;
    for recipient_index in 0..actors.len() {
        if actors[recipient_index].hp == 0
            || actor_configs[recipient_index].character_id == "character:1076"
            || actors[recipient_index].timepiece().is_some()
        {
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
            if use_stack {
                stack_grants[grant_count] = Some(grant);
            } else {
                heap_grants.push(grant);
            }
            grant_count += 1;
        }
    }
    if grant_count == 1 {
        let grant = if use_stack {
            stack_grants[0].take().expect("single grant")
        } else {
            heap_grants.into_iter().next().expect("single grant")
        };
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
        if use_stack {
            for slot in &mut stack_grants[..grant_count] {
                push_grant(&mut recipients, slot.take().expect("stack grant"));
            }
        } else {
            for grant in heap_grants {
                push_grant(&mut recipients, grant);
            }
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

fn direct_packet_energy_policy(
    request: &GameScenarioRequest,
    character_id: &str,
    ability_id: &str,
    effect_id: &str,
) -> Option<DirectPacketEnergyPolicy> {
    if let Some(policy) =
        crate::registry::owned_direct_packet_energy(request, character_id, ability_id, effect_id)
    {
        return Some(policy);
    }
    if matches!(
        (character_id, ability_id, effect_id),
        (
            "character:1070",
            "GA_Mitsuki_Melee",
            "GE_Player_Mitsuki_EvadeBranch_Damage" | "GE_Player_Mitsuki_EvadeBranch_Power_Damage"
        )
    ) {
        return Some(DirectPacketEnergyPolicy {
            trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
            event_kind: "aurelia_direct_packet_energy_grant",
        });
    }
    if matches!(
        (character_id, ability_id, effect_id),
        (
            "character:1071",
            "GA_Chaos071_QTE",
            "GE_Player_Chaos_QTE1_Damage"
        )
    ) {
        return Some(DirectPacketEnergyPolicy {
            trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
            event_kind: "chaos_qte_direct_packet_energy_grant",
        });
    }
    if matches!(
        (character_id, ability_id, effect_id),
        (
            "character:1070",
            "GA_Mitsuki_Melee",
            "GE_Player_Mitsuki_AirAttack_Damage" | "GE_Player_Mitsuki_EvadeBranch_Damage"
        ) | (
            "character:1003",
            "GA_Sagiri_Melee",
            "GE_Player_Sagiri_AirAttack1_Damage"
        )
    ) {
        let event_kind = match character_id {
            "character:1070" => "aurelia_direct_packet_energy_grant",
            "character:1003" => "sakiri_direct_packet_energy_grant",
            _ => unreachable!("direct packet match restricts owner identity"),
        };
        return Some(DirectPacketEnergyPolicy {
            trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
            event_kind,
        });
    }
    None
}

fn direct_packet_energy_is_unmodeled(
    character_id: &str,
    ability_id: &str,
    effect_id: &str,
) -> bool {
    matches!(
        (character_id, ability_id, effect_id),
        (
            "character:1025",
            "GA_Hathor_Melee",
            "GE_Player_Hathor_Branch_Damage" | "GE_Player_Hathor_AirAttack_Damage"
        ) | (
            "character:1054",
            "GA_Daffodill_Melee",
            "GE_Player_Daffodill_Branch1_Damage"
                | "GE_Player_Daffodill_Branch2_Damage"
                | "GE_Player_Daffodill_Branch3_Damage"
                | "GE_Player_Daffodill_Branch4_Damage"
                | "GE_Player_Daffodill_Branch5_Damage"
                | "GE_Player_Daffodill_Branch6_Damage"
                | "GE_Player_Daffodill_Branch7_Damage"
                | "GE_Player_Daffodill_EntryAttack1_Damage"
                | "GE_Player_Daffodill_EntryAttack2_Damage"
                | "GE_Player_Daffodill_EntryAttack4_Damage"
        ) | (
            "character:1070",
            "GA_Mitsuki_Melee",
            "GE_Player_Mitsuki_AirAttack_Damage" | "GE_Player_Mitsuki_EvadeBranch_Damage"
        ) | (
            "character:1003",
            "GA_Sagiri_Melee",
            "GE_Player_Sagiri_AirAttack1_Damage"
        )
    )
}

fn actor_element(character_id: &str) -> Result<ntesim_data::character::Element, String> {
    Ok(ntesim_data::character::definition(character_id)?.element)
}
