use super::ContentEvent;
impl ContentEvent {
    pub(crate) fn timer_clock(&self) -> ntesim_core::kernel::timing::ClockDomain {
        use crate::characters::skia::entry_state::Boundary as SkiaBoundary;
        use crate::simulation::timer_policy::action;
        use ContentEvent::*;
        use ntesim_core::kernel::timing::ClockDomain;

        match self {
            Exe(event) => event.domain(),
            MintClock(event) => event.timer_clock(),
            NanallyClock(event) => event.timer_clock(),
            NitsaThrowContact { .. } | NitsaReforged { .. } => ClockDomain::Absolute,
            NitsaClock(event) => event.timer_clock(),
            HathorClock(event) => event.timer_clock(),
            HathorAir(event) => event.timer_clock(),
            HathorBranch(event) => event.timer_clock(),
            HanielClock(event) => event.timer_clock(),
            Fadia(event) => event.timer_clock(),
            Blackbird(event) => event.timer_clock(),
            Chaos(event) => event.timer_clock(),
            Akane(event) => event.timer_clock(),
            AdlerSkillMarker(marker) => marker.timer_clock(),
            Elyms(event) => event.timer_clock(),
            Shinku(event) => event.timer_clock(),
            Chiz(event) => event.timer_clock(),
            ZankouBurst(event) => event.timer_clock(),
            ZankouForms(event) => event.timer_clock(),
            HotoriTimepiece(event) => event.timer_clock(),
            HotoriKatana(_) => ClockDomain::Absolute,
            Edgar(event) => event.timer_clock(),
            IroiClock(event) => event.timer_clock(),
            Daffodil(event) => event.timer_clock(),
            Haniel(event) => event.timer_clock(),
            FadiaEffects(event) => event.timer_clock(),
            JiuyuanPactApply(application) => {
                action(application.actor_index, application.command_index, false)
            }
            LacrimosaSkillFollowup {
                actor_index,
                command_index,
            } => action(*actor_index, *command_index, false),
            LacrimosaNightmareApply { application, .. } => {
                action(application.actor_index, application.command_index, false)
            }
            ZankouVileAshApply(application) => {
                action(application.actor_index, application.command_index, false)
            }
            SkiaEntryState {
                actor_index,
                boundary:
                    SkiaBoundary::CritRate { command_index } | SkiaBoundary::Begin { command_index },
                ..
            }
            | LinkoSync {
                actor_index,
                command_index,
                ..
            }
            | JiuyuanForceGrow {
                actor_index,
                command_index,
                ..
            }
            | JiuyuanSkillBullets {
                actor_index,
                command_index,
            }
            | JiuyuanNormalBullet {
                actor_index,
                command_index,
            }
            | AureliaSkillCadenza {
                actor_index,
                command_index,
            }
            | AureliaSkillFinish {
                actor_index,
                command_index,
            }
            | BaicangFieldWords {
                actor_index,
                command_index,
                ..
            }
            | IroiBurstHeal {
                source_actor_index: actor_index,
                command_index,
                ..
            }
            | BaicangSkillFlight {
                actor_index,
                command_index,
            }
            | BaicangHitstop {
                actor_index,
                command_index,
                ..
            }
            | IroiDreamRelease {
                actor_index,
                command_index,
                ..
            } => action(*actor_index, *command_index, false),
            BlossomBudExpiry { .. } | BaicangDomainEnd { .. } | IroiDreamEnd { .. } => {
                ClockDomain::ObjectLifetime
            }
            _ => ClockDomain::World,
        }
    }

    pub(crate) fn requires_followup_wait(&self) -> bool {
        match self {
            Self::MintClock(marker) => marker.requires_followup_wait(),
            Self::Chiz(crate::characters::chiz::events::Event::HitPause { .. }) => false,
            _ => true,
        }
    }

    /// A landed Normal's pending slowdown follows the avatar, even across a
    /// Jump. A Chiz Skill can instead belong to a separate, continuing image.
    pub(crate) fn carries_hit_pause(&self, replacing_cast: bool) -> bool {
        use crate::characters::chiz::events::Event as ChizEvent;
        match self {
            Self::BaicangHitstop { .. } | Self::Chiz(ChizEvent::HitPause { .. }) => true,
            Self::Chiz(ChizEvent::PressPause { .. }) => replacing_cast,
            _ => false,
        }
    }

    pub(crate) fn immediate_at_same_timestamp(&self) -> bool {
        use ContentEvent::*;

        match self {
            Haniel(event) => event.immediate_at_same_timestamp(),
            Akane(event) => event.immediate_at_same_timestamp(),
            Elyms(event) => event.immediate_at_same_timestamp(),
            IroiClock(event) => event.immediate_at_same_timestamp(),
            Edgar(event) => event.immediate_at_same_timestamp(),
            BuffLifecycleExpiry
            | BlossomBudExpiry { .. }
            | MotorCandyTick { .. }
            | LacrimosaRecovery { .. }
            | EdgarHealTick { .. }
            | BaicangDomainTick { .. }
            | BaicangDomainEnd { .. }
            | PoliceRatWhiskerTick { .. }
            | BlackBookDesignateTick { .. }
            | JiuyuanPactTick { .. }
            | JiuyuanPactClose { .. }
            | IroiDreamTick { .. }
            | IroiDreamEnd { .. }
            | IroiBudCopyCheck { .. }
            | LinkoXiaozhenPulse { .. }
            | NanallyUnderboss(_)
            | Exe(_)
            | ZankouCombat(_)
            | Shinku(_) => false,
            _ => true,
        }
    }

    pub(crate) fn mode_clock_key(&self) -> Option<(usize, u64)> {
        match self {
            Self::HotoriTimepiece(event) => event.mode_clock_key(),
            Self::HotoriKatana(event) => Some(event.mode_clock_key()),
            _ => None,
        }
    }

    pub(crate) fn project_pause(&mut self, paused_us: u64) {
        let shift = |time: &mut u64| {
            *time = time
                .checked_add(paused_us)
                .expect("validated absolute timer projection");
        };
        match self {
            Self::JiuyuanPactTick { planted_us, .. } => shift(planted_us),
            Self::Haniel(event) => event.project_pause(shift),
            Self::BlackBookArcStartupComplete {
                cooldown_until_us, ..
            } => shift(cooldown_until_us),
            _ => {}
        }
    }
}
