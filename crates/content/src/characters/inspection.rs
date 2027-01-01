//! Bind read-only Replay descriptions to their mechanic owners.
use super::RuntimeState;
use crate::runtime_api::{HitModifiers, inspection::EffectInspection};
use crate::simulation::ExactFraction;
use ntesim_core::{buffs::dispatch::BuffRecipient::SelfActor, kernel::timing::ClockDomain};

/// A pending removal can precede the managed expiry. Share that deadline with
/// every observer of the status, including other characters counting debuffs.
pub(crate) fn status_deadline(
    ctx: &EffectInspection<'_>,
    index: usize,
    status: &ntesim_core::buffs::dispatch::ActiveBuffInstance,
) -> Result<Option<(ClockDomain, u64)>, String> {
    let deadline = crate::runtime_api::inspection::buff_deadline(status);
    if status.id == super::jiuyuan::pact::STATUS
        && let RuntimeState::Jiuyuan(state) = &ctx.state.actors[status.owner_actor].character
        && let Some(pact) = state.pacts.get(&index)
    {
        let close = ctx.clock_deadline(ClockDomain::World, pact.projected_close_us()?)?;
        if deadline.is_none_or(|(_, end)| close.1 < end) {
            return Ok(Some(close));
        }
    }
    Ok(deadline)
}

pub(crate) fn observe(ctx: &mut EffectInspection<'_>) -> Result<(), String> {
    let owner = || {
        ctx.state.inspection_modifiers(
            ctx.config,
            ctx.slot,
            HitModifiers::new(ExactFraction::default())?,
        )
    };
    let charge_bonus = || {
        ExactFraction::from_ratio(ctx.actor.charge_multiplier)?.sub(ExactFraction::from_ratio(
            ctx.config.base_charge_efficiency(),
        )?)
    };
    let crit_rate = || crate::registry::crit_rate_bonus(&ctx.critical());
    match &ctx.actor.character {
        RuntimeState::Adler(_) => super::adler::skill::observe_effects(ctx),
        RuntimeState::Chiz(state) if state.hoarding_active => ctx.add(
            "chiz.b4_hoarding",
            SelfActor,
            &[("charge_efficiency", charge_bonus()?)],
            None,
        ),
        RuntimeState::Exe(state) => {
            ctx.add(
                "exe.r3",
                SelfActor,
                &[("charge_efficiency", charge_bonus()?)],
                None,
            )?;
            state.observe_rating(ctx)?;
            ctx.add(
                "exe.burst_overclock",
                SelfActor,
                &[("damage_bonus", super::exe::passives::stack_damage(state)?)],
                None,
            )
        }
        RuntimeState::Jiuyuan(_) => {
            ctx.add(
                "jiuyuan.a1_rose_pact",
                SelfActor,
                &[("atk_percent", owner()?.atk_percent)],
                None,
            )?;
            super::jiuyuan::awakenings::observe_effects(ctx)
        }
        RuntimeState::Sakiri(_) => super::sakiri::awakenings::observe_effects(ctx),
        RuntimeState::Skia(_) => super::skia::awakenings::observe_effects(ctx),
        RuntimeState::Daffodil(state) => {
            ctx.add(
                "daffodil.insight_eyes",
                SelfActor,
                &[("damage_bonus", owner()?.damage_bonus)],
                Some((ClockDomain::World, state.insight_until_us)),
            )?;
            ctx.add(
                "daffodil.a6",
                SelfActor,
                &[(
                    "defense_ignore",
                    super::daffodil::awakenings::passive_defense_ignore(ctx.config),
                )],
                None,
            )
        }
        RuntimeState::Lacrimosa(_) => ctx.add(
            "lacrimosa.r6",
            SelfActor,
            &[(
                "defense_ignore",
                super::lacrimosa::awakenings::passive_defense_ignore(ctx.config),
            )],
            None,
        ),
        RuntimeState::Iroi(_) => ctx.add(
            "iroi.r6_regression",
            SelfActor,
            &[
                ("crit_rate_bonus", crit_rate()?),
                ("damage_bonus", owner()?.damage_bonus),
            ],
            None,
        ),
        RuntimeState::Fadia(state) => ctx.add(
            "fadia.a5_lilith",
            SelfActor,
            &[("crit_rate_bonus", crit_rate()?)],
            state
                .lilith_until_us
                .map(|until| (ClockDomain::World, until)),
        ),
        RuntimeState::Nitsa(_) => ctx.add(
            "nitsa.a2",
            SelfActor,
            &[("crit_rate_bonus", crit_rate()?)],
            None,
        ),
        RuntimeState::Shinku(_) => {
            let (a1, r6) = super::shinku::awakenings::defense_ignore_parts(ctx.config);
            let rate = crit_rate()?;
            ctx.add("shinku.a1", SelfActor, &[("defense_ignore", a1)], None)?;
            ctx.add(
                "shinku.r6",
                SelfActor,
                &[("crit_rate_bonus", rate), ("defense_ignore", r6)],
                None,
            )
        }
        RuntimeState::Nanally(_) => super::nanally::awakenings::observe_effects(ctx),
        RuntimeState::Aurelia(_) => super::aurelia::awakenings::observe_effects(ctx),
        RuntimeState::Baicang(_) => super::baicang::awakenings::observe_effects(ctx),
        RuntimeState::Hathor(_) => super::hathor::awakenings::observe_effects(ctx),
        RuntimeState::Blackbird(_) => super::blackbird::awakenings::observe_effects(ctx),
        RuntimeState::Hotori(_) => super::hotori::awakenings::observe_effects(ctx),
        RuntimeState::Elyms(_) => super::elyms::awakenings::observe_effects(ctx),
        RuntimeState::Mint(_) => super::mint::awakenings::observe_effects(ctx),
        RuntimeState::Linko(_) => super::linko::awakenings::observe_effects(ctx),
        RuntimeState::Chaos(_) => super::chaos::awakenings::observe_effects(ctx),
        _ => Ok(()),
    }
}
