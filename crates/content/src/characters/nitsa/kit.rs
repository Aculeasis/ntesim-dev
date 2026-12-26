use crate::registry::traits::{CharacterKit, EnergyPolicy};
use crate::runtime_api::{
    ActorHitContext, CallbackContext, CastContext, CriticalContext, DamageContext, HitModifiers,
    NovaEndEffect,
};
use crate::simulation::{ExactFraction, GameActorConfig, GameScenarioRequest, state::ActorRuntime};

pub(crate) struct Kit;

impl EnergyPolicy for Kit {
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Nitsa",
            abilities: &[
                "GA_Nitsa_Melee",
                super::SKILL,
                super::INTO,
                super::DREAD,
                super::BURST,
                "GA_Nitsa_QTE",
                "GA_Nitsa_PerfectEvade",
            ],
            source: crate::simulation::GameEnergySource::NitsaHit,
            event_kind: "nitsa_ordinary_hit_energy_grant",
        }
    }
}

impl CharacterKit for Kit {
    fn cancel_after_defeat(&self, effect_id: &str) -> bool {
        // A lethal hit can precede a queued Gambit or Checkmate at the same timestamp.
        crate::characters::action_packet_bindings::direct_attack(
            super::ID,
            "GA_Nitsa_Melee",
            effect_id,
        )
        .is_some()
    }

    fn initialize(
        &self,
        _request: &GameScenarioRequest,
        config: &GameActorConfig,
        actor: &mut ActorRuntime,
    ) -> Result<(), String> {
        super::initialize(config, actor)
    }

    fn initialize_combat(&self, ctx: &mut CallbackContext<'_>, owner: usize) -> Result<(), String> {
        super::battle_entry(ctx, owner)
    }

    fn on_cast(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        super::cast(ctx)
    }

    fn on_hit(&self, ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        super::on_hit(ctx)
    }

    fn damage_bonus(
        &self,
        ctx: &DamageContext<'_>,
        bonus: HitModifiers,
    ) -> Result<HitModifiers, String> {
        super::effects::damage(ctx, bonus)
    }

    fn crit_rate_bonus(&self, ctx: &CriticalContext<'_>) -> Result<ExactFraction, String> {
        ExactFraction::new(
            if ctx.config.awakening.has_effect(2) {
                3
            } else {
                0
            },
            25,
        )
    }

    fn hit_reaction(
        &self,
        request: &GameScenarioRequest,
        actor: usize,
        runtime: &ActorRuntime,
        _command: usize,
        effect: &str,
    ) -> Result<Option<(usize, ntesim_data::reaction_values::ReactionResult)>, String> {
        super::reactions::hit_reaction(request, actor, runtime, effect)
    }

    fn nova_removed(
        &self,
        ctx: &mut CallbackContext<'_>,
        owner: usize,
        target: usize,
        generation: u64,
        _command: usize,
        ended: bool,
    ) -> Result<Option<NovaEndEffect>, String> {
        crate::simulation::reactions::enhancement::end(
            ctx.request,
            ctx.state,
            owner,
            target,
            generation,
            ended,
        )
    }
}
