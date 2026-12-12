use crate::registry::traits::{ActionPolicy, CharacterKit, EnergyPolicy, FieldPolicy};
use crate::runtime_api::{ActorHitContext, CastContext, DamageContext, HitContext, HitModifiers};
use crate::simulation::state::ActorRuntime;
use crate::simulation::{ExactFraction, GameActorConfig, GameScenarioRequest};

pub(crate) struct Kit;

impl ActionPolicy for Kit {
    fn aim_packet(&self) -> Option<&'static str> {
        Some("GE_Player_Kuhara_AimAttack_Damage")
    }
    fn recovery_lock_override(
        &self,
        request: &GameScenarioRequest,
        actor: &ActorRuntime,
        input: &str,
        _now: u64,
    ) -> Option<u64> {
        if input == "switch_actor"
            && let Some(gate) = super::skill::burst_switch(actor, request)
        {
            return Some(gate);
        }
        super::normal::recovery(actor, input)
    }
    fn primary_packet(&self, ability: &str) -> Option<&'static str> {
        super::primary_packet(ability)
    }
    fn committed_input(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        _command_index: usize,
        actor: usize,
        _input: crate::simulation::PlayerInput,
    ) -> Result<(), String> {
        let runtime = &mut ctx.state.actors[actor];
        super::normal::stop(runtime, ctx.queue, actor)?;
        runtime.character.reset_normal_chain();
        Ok(())
    }
    fn project_action(
        &self,
        kind: &str,
        _ability: &str,
        timing: &mut crate::runtime_api::ActionTiming,
    ) {
        if let Some(values) = super::skill::public_timing(kind) {
            (timing.recovery_us, timing.cooldown_us, timing.hit_delay_us) = values;
        }
    }
    fn source_window(&self, _action: &str, window: crate::simulation::SourceActionWindow) -> bool {
        matches!(
            window,
            crate::simulation::SourceActionWindow::Attack
                | crate::simulation::SourceActionWindow::Dash
        )
    }
    fn redirect_deadline(
        &self,
        _actor: &ActorRuntime,
        _ability: &str,
        _command: usize,
        _held: bool,
    ) -> crate::characters::redirect_swap::Redirect {
        crate::characters::redirect_swap::Redirect::Bound(None)
    }
}

impl FieldPolicy for Kit {
    fn leave_actor(
        &self,
        runtime: &mut ActorRuntime,
        owner: usize,
        queue: &mut crate::simulation::timer_queue::EventQueue,
        _now: u64,
        _continue_redirect: bool,
    ) -> Result<(), String> {
        super::normal::stop(runtime, queue, owner)?;
        Ok(())
    }
    fn validate_interrupt(&self, _request: &GameScenarioRequest) -> Result<(), String> {
        Ok(())
    }
    fn interrupt(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        owner: usize,
        event_index: usize,
    ) -> Result<crate::simulation::GameActorInterruptReceipt, String> {
        super::normal::interrupt(ctx, owner, event_index)
    }
    fn single_packet_support(&self) -> Option<&'static crate::runtime_api::SinglePacketSupport> {
        Some(&super::SUPPORT)
    }
    fn on_single_support_contact(&self, actor: &mut ActorRuntime) -> Result<(), String> {
        super::resource::add(actor, 2)
    }
    fn on_defeat(&self, actor: &mut ActorRuntime) {
        super::resource::defeat(actor);
    }
}

impl EnergyPolicy for Kit {
    fn direct_packet_energy(
        &self,
        ability: &str,
        packet: &str,
    ) -> Option<crate::runtime_api::DirectPacketEnergyPolicy> {
        let entry = &super::SUPPORT.entry;
        (ability == entry.ability_id && packet == entry.damage_effect_id).then_some(
            crate::runtime_api::DirectPacketEnergyPolicy {
                event_kind: "jiuyuan_support_hit_energy_grant",
                trigger: crate::runtime_api::PacketEnergyTrigger::AppliedHpLoss,
            },
        )
    }
    fn hit_energy(&self) -> &'static crate::runtime_api::HitEnergy {
        &crate::runtime_api::HitEnergy {
            display_name: "Jiuyuan",
            abilities: &["GA_Kuhara_Melee", "GA_Kuhara_Skill"],
            source: crate::simulation::GameEnergySource::JiuyuanHit,
            event_kind: "jiuyuan_ordinary_hit_energy_grant",
        }
    }
}

impl CharacterKit for Kit {
    fn reads_owned_status_counts(&self) -> bool {
        true
    }
    fn on_hit(&self, ctx: &mut ActorHitContext<'_>) -> Result<(), String> {
        super::normal::contact(ctx)?;
        super::skill::contact(ctx)
    }
    fn initialize(
        &self,
        _request: &GameScenarioRequest,
        config: &GameActorConfig,
        actor: &mut ActorRuntime,
    ) -> Result<(), String> {
        super::resource::initialize(config, actor)
    }
    fn on_cast(&self, ctx: &mut CastContext<'_>) -> Result<(), String> {
        super::skill::on_cast(ctx)
    }
    fn damage_bonus(
        &self,
        ctx: &DamageContext<'_>,
        bonus: HitModifiers,
    ) -> Result<HitModifiers, String> {
        super::awakenings::damage_bonus(ctx, bonus)
    }
    fn crit_bonus(&self, ctx: &DamageContext<'_>) -> Result<ExactFraction, String> {
        super::awakenings::crit_bonus(ctx)
    }
    fn crit_rate_bonus(&self, ctx: &DamageContext<'_>) -> Result<ExactFraction, String> {
        super::awakenings::crit_rate_bonus(ctx)
    }
    fn defense_ignore(&self, ctx: &DamageContext<'_>) -> Result<ExactFraction, String> {
        super::awakenings::defense_ignore(ctx)
    }
    fn cast_buff_duration(&self, _config: &GameActorConfig, ability: &str) -> Option<u64> {
        super::buff_duration(ability)
    }
    fn has_before_hit(&self) -> bool {
        true
    }
    fn before_hit(&self, ctx: &mut HitContext<'_>) -> Result<(), String> {
        super::skill::before_hit(ctx)
    }
    fn on_connected_packet(
        &self,
        ctx: &mut crate::runtime_api::CallbackContext<'_>,
        command_index: usize,
        hit: &crate::simulation::hit_history::ConnectedHit<'_>,
    ) -> Result<(), String> {
        let effect = hit.damage_effect_id;
        let hit = hit.hit;
        match effect {
            "GE_Player_Kuhara_UltraSkill4_Damage" => {
                super::pact::on_ultra4_hit(ctx, hit.actor_index, hit.target_index, command_index)?;
            }
            "GE_Player_Kuhara_BranchPower_Damage" => {
                super::pact::on_branch_power_hit(
                    ctx,
                    hit.actor_index,
                    hit.target_index,
                    command_index,
                )?;
            }
            _ => {}
        }
        Ok(())
    }
    fn cancel_after_defeat(&self, effect_id: &str) -> bool {
        super::pact::is_packet(effect_id)
    }
}
