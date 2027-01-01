use super::parameters::PARAMETERS;
use crate::runtime_api::{DamageContext, DamageSourceContext};
use crate::simulation::ExactFraction;

pub(crate) fn damage_bonus(
    ctx: &DamageContext<'_>,
    mut dmg_bonus: crate::runtime_api::HitModifiers,
) -> Result<crate::runtime_api::HitModifiers, String> {
    let actor_config = ctx.config;

    if actor_config.character_id != "character:1071" {
        return Ok(dmg_bonus);
    }
    dmg_bonus = super::remora::damage_bonus(ctx, dmg_bonus)?;

    let has_warrant = ctx.has_status("chaos.warrant");

    // per DT_ChaosEffectFigure.json Chaos_HuntMarkDamageUp = 0.20
    if has_warrant {
        let cached = match &ctx.actor.character {
            crate::characters::RuntimeState::Chaos(state) => state.warrant_bonus,
            _ => None,
        };
        let bonus = match cached {
            Some(bonus) => bonus,
            None => super::parameters::warrant_bonus(actor_config)?,
        };
        dmg_bonus = dmg_bonus.add_damage(bonus)?;
    }

    // per 1071AwakenEffect.json / DT_ChaosEffectFigure.json Chaos_Star5DamageUp = 0.20
    if actor_config.awakening.has_effect(5)
        && has_warrant
        && ctx.owned_status_counts.get("chaos.warrant") == Some(&1)
    {
        dmg_bonus = dmg_bonus.add_damage(PARAMETERS.a5_single_target_damage_bonus)?;
    }

    Ok(dmg_bonus)
}

/// per 1071AwakenEffect.json / DT_ChaosEffectFigure.json Chaos_Star2DefIgnore = 0.20.
pub(crate) fn defense_ignore(ctx: &DamageSourceContext<'_>) -> Result<ExactFraction, String> {
    if ctx.config.character_id != "character:1071" {
        return ExactFraction::new(0, 1);
    }

    if ctx.config.awakening.has_effect(2) && ctx.has_status("chaos.warrant") {
        Ok(PARAMETERS.a2_defense_ignore)
    } else {
        ExactFraction::new(0, 1)
    }
}

pub(crate) fn observe_effects(
    ctx: &mut crate::runtime_api::inspection::EffectInspection<'_>,
) -> Result<(), String> {
    use crate::runtime_api::inspection::buff_deadline;
    use crate::simulation::GameEffectCondition;
    use ntesim_core::buffs::dispatch::{BuffRecipient, TargetRecipient};

    let slot = ctx.slot;
    let state = ctx.state;
    let marks = state.buffs.instances().iter().filter(|buff| {
        buff.owner_actor == slot
            && buff.id == "chaos.warrant"
            && matches!(buff.recipient, BuffRecipient::SpecificTarget(TargetRecipient::Index(index))
                if state.targets[index].hp_current > 0)
    });
    // Only a unique longest mark can gain A5 between observations. A new
    // application, transfer or death replaces this prediction at its own boundary.
    let mut latest = 0;
    let mut previous = 0;
    for buff in marks.clone() {
        let end = buff_deadline(buff).map_or(u64::MAX, |(_, end)| end);
        previous = previous.max(latest.min(end));
        latest = latest.max(end);
    }
    if latest == 0 {
        return Ok(());
    }
    let base = super::parameters::warrant_bonus(ctx.config)?;
    let single = if ctx.config.awakening.has_effect(5) {
        Some(base.add(PARAMETERS.a5_single_target_damage_bonus)?)
    } else {
        None
    };
    let ignore = if ctx.config.awakening.has_effect(2) {
        PARAMETERS.a2_defense_ignore
    } else {
        ExactFraction::default()
    };
    for buff in marks {
        let (damage, condition) = match single {
            Some(total) if previous == 0 => (total, GameEffectCondition::WarrantSingle),
            Some(total) if buff_deadline(buff).map_or(u64::MAX, |(_, end)| end) > previous => (
                base,
                GameEffectCondition::WarrantSingleAfter {
                    at_us: previous,
                    damage_bonus: total,
                },
            ),
            _ => (base, GameEffectCondition::WarrantOwner),
        };
        ctx.supplement(
            buff,
            &[("damage_bonus", damage), ("defense_ignore", ignore)],
            Some(condition),
        )?;
    }
    Ok(())
}
