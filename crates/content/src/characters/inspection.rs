//! Bind read-only Replay descriptions to their mechanic owners.
use super::RuntimeState;
use crate::runtime_api::inspection::EffectInspection;

pub(crate) fn observe(ctx: &mut EffectInspection<'_>) -> Result<(), String> {
    match &ctx.actor.character {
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
