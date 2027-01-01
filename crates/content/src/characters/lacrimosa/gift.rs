use crate::{
    build::PublicAction,
    runtime_api::CastContext,
    simulation::{ExactFraction, state::ActorRuntime, timer_state::future},
};
use ntesim_core::buffs::dispatch::BuffRecipient;
use std::collections::BTreeMap;

const SKILL: &str = "GA_Lacrimosa_Skill";
const NORMAL: &str = "GA_Lacrimosa_Melee";
const MORNING: &str = "GE_Player_Lacrimosa_Skill1_Damage";
const TOMATO: &str = "GE_boss_018_act019_Steal_Dmg_BP";
const TOME: &str = "GE_Boss_09_act08_Steal_Dmg_BP";
const SWALLOW: &str = "GE_boss_08_act11_Steal_Dmg01_BP";
const ARACHNE: &str = "GE_boss_10_act03_Dmg02_Steal_BP";
const RIDER: &str = "GE_boss_13_act01_Dmg01_Steal_BP";
const RIDER_SLAM: &str = "GE_boss_13_act01_Dmg02_Steal_BP";

// Skill.1 activates the transformation. Timings inside each stolen montage
// are relative to that event. Natural recovery includes the exit montage.
const ACTIVATE_US: u64 = 250_000;
const COOLDOWN_MARKER_US: u64 = 230_524;
const EXIT_US: u64 = 1_066_667;
const TOMATO_RETURN_US: u64 = 3_350_000;
const RIDER_INPUT_US: u64 = ACTIVATE_US + 248_921;
const RIDER_INPUT_END_US: u64 = ACTIVATE_US + 853_289;
const RIDER_SPIN_END_US: u64 = ACTIVATE_US + 1_050_000;
const RIDER_SLAM_CONTACT_US: u64 = 753_178;
const RIDER_SLAM_RECOVERY_US: u64 = 1_666_667 + EXIT_US;
pub(super) const MORNING_TIMING: (u64, u64) = (1_200_000, 0);

#[derive(Clone, Copy, Debug, Default)]
pub(crate) enum Technique {
    #[default]
    Morning,
    Tomato,
    Tome,
    Swallow,
    Arachne,
    Rider,
}

struct Profile {
    packet: &'static str,
    montage_us: u64,
    contacts: &'static [(u64, u8)],
}

impl Technique {
    pub(crate) fn parse(name: &str) -> Result<Self, String> {
        match name {
            "morning" => Ok(Self::Morning),
            "tomato" => Ok(Self::Tomato),
            "tome" => Ok(Self::Tome),
            "swallow" => Ok(Self::Swallow),
            "arachne" => Ok(Self::Arachne),
            "rider" => Ok(Self::Rider),
            _ => Err(format!(
                "Unknown Lacrimosa technique '{name}'. Use morning, tomato, tome, swallow, arachne or rider."
            )),
        }
    }

    fn for_packet(packet: &str) -> Option<Self> {
        match packet {
            TOMATO => Some(Self::Tomato),
            TOME => Some(Self::Tome),
            SWALLOW => Some(Self::Swallow),
            ARACHNE => Some(Self::Arachne),
            RIDER => Some(Self::Rider),
            _ => None,
        }
    }

    fn profile(self) -> Option<Profile> {
        let (packet, montage_us, contacts): (_, _, &[_]) = match self {
            Self::Morning => return None,
            Self::Tomato => (
                TOMATO,
                3_247_617,
                &[
                    (1_129_437, 6),
                    (1_311_366, 6),
                    (1_452_479, 4),
                    (1_881_980, 6),
                    (2_112_177, 6),
                    (2_293_490, 4),
                ],
            ),
            Self::Tome => (TOME, 3_643_333, &[(1_133_920, 1), (2_012_068, 1)]),
            Self::Swallow => (SWALLOW, 2_980_000, &[(948_178, 1), (2_159_996, 1)]),
            Self::Arachne => (ARACHNE, 2_546_467, &[(1_303_168, 1)]),
            Self::Rider => (RIDER, 1_050_000, &[(203_643, 1)]),
        };
        Some(Profile {
            packet,
            montage_us,
            contacts,
        })
    }

    pub(crate) fn project(self, action: &mut PublicAction) {
        if let Some(profile) = self.profile() {
            let recovery = ACTIVATE_US + profile.montage_us + EXIT_US;
            if let Some(mut ability) =
                crate::runtime_api::SourceAbility::from_command(&action.command)
            {
                set_command(
                    &mut ability,
                    profile.packet,
                    recovery,
                    ACTIVATE_US + profile.contacts[0].0,
                    super::sleep_in::COOLDOWN_US + COOLDOWN_MARKER_US,
                );
                action.command = ability.into_command();
            }
            action.advance_us = recovery;
        }
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct State {
    return_at: Option<u64>,
    rider: Option<RiderSpin>,
}

#[derive(Clone, Debug)]
struct RiderSpin {
    input_at: u64,
    input_until: u64,
    end_at: u64,
}

impl RiderSpin {
    fn accepts_press(&self, now: u64) -> bool {
        (self.input_at..self.input_until).contains(&now)
    }
}

impl State {
    pub(crate) fn pause_action(&mut self, from: u64, delta: u64) -> Result<(), String> {
        if let Some(return_at) = &mut self.return_at {
            future(return_at, from, delta)?;
        }
        if let Some(spin) = &mut self.rider {
            future(&mut spin.input_at, from, delta)?;
            future(&mut spin.input_until, from, delta)?;
            future(&mut spin.end_at, from, delta)?;
        }
        Ok(())
    }
}

fn state(actor: &ActorRuntime) -> Option<&super::skill::State> {
    match &actor.character {
        crate::characters::RuntimeState::Lacrimosa(state) => Some(state),
        _ => None,
    }
}

pub(crate) fn has_rider_window(actor: &ActorRuntime, now: u64) -> bool {
    state(actor)
        .and_then(|state| state.gift.rider.as_ref())
        .is_some_and(|spin| now < spin.end_at)
}

pub(crate) fn is_slam(ability: &str, packet: &str) -> bool {
    ability == SKILL && packet == RIDER_SLAM
}

fn set_command(
    command: &mut crate::runtime_api::SourceAbility<'_>,
    packet: &'static str,
    recovery: u64,
    delay: u64,
    cooldown: u64,
) {
    command.ability_id = SKILL;
    command.damage_effect_id = packet;
    command.recovery_us = recovery;
    command.hit_delay_us = delay;
    command.cooldown_us = cooldown;
}

pub(crate) fn select_command(
    actor: &ActorRuntime,
    command: &mut crate::runtime_api::SourceAbility<'_>,
) {
    let Some(state) = state(actor) else { return };
    let now = command.timestamp_us;
    if command.ability_id == SKILL
        && Technique::for_packet(command.damage_effect_id).is_some()
        && state.sleep_in.extra_ready(now)
    {
        set_command(
            command,
            MORNING,
            MORNING_TIMING.0,
            MORNING_TIMING.1,
            super::sleep_in::COOLDOWN_US,
        );
    } else if command.ability_id == NORMAL
        && let Some(spin) = &state.gift.rider
        && spin.accepts_press(now)
    {
        let remaining = spin.end_at - now;
        set_command(
            command,
            RIDER_SLAM,
            remaining + RIDER_SLAM_RECOVERY_US,
            remaining + RIDER_SLAM_CONTACT_US,
            0,
        );
    }
}

pub(crate) fn validate_packet(
    actor: &ActorRuntime,
    ability: &str,
    packet: &str,
    now: u64,
) -> Result<(), String> {
    if ability != SKILL {
        return Ok(());
    }
    let Some(state) = state(actor) else {
        return Ok(());
    };
    if packet == RIDER_SLAM
        && !state
            .gift
            .rider
            .as_ref()
            .is_some_and(|spin| spin.accepts_press(now))
    {
        return Err("Headless Rider's slam requires an input during its spin.".into());
    }
    if Technique::for_packet(packet).is_some() && state.sleep_in.extra_ready(now) {
        return Err("Lacrimosa's earned Sleep In cast uses Morning Tomato.".into());
    }
    Ok(())
}

pub(crate) fn recovery_override(actor: &ActorRuntime, ability: &str, now: u64) -> Option<u64> {
    let gift = &state(actor)?.gift;
    if actor.locked_until_us <= now {
        return None;
    }
    match ability {
        NORMAL => gift
            .rider
            .as_ref()
            .filter(|spin| now < spin.input_at)
            .map(|spin| spin.input_at),
        SKILL => gift
            .rider
            .as_ref()
            .filter(|spin| spin.accepts_press(now))
            .map(|spin| spin.input_at),
        _ => None,
    }
}

pub(crate) fn on_exit(actor: &mut ActorRuntime, now: u64) -> Result<(), String> {
    let state = actor.character.lacrimosa_mut()?;
    if let Some(return_at) = std::mem::take(&mut state.gift).return_at {
        actor.switch_cooldown_until_us = actor.switch_cooldown_until_us.max(return_at);
        actor.locked_until_us = now;
    }
    Ok(())
}

pub(super) fn on_cast(ctx: &mut CastContext<'_>) -> Result<bool, String> {
    let packet = ctx
        .packet_metadata
        .map(|packet| packet.damage_effect_id.as_str());
    // A recorded transformation grants its effects without changing the
    // real owner's return lock, spin input or earned Morning Tomato follow-up.
    let live = if ctx.is_playback() {
        None
    } else {
        let state = ctx.actor.character.lacrimosa_mut()?;
        state.gift = State::default();
        Some(state)
    };
    if ctx.ability_id != SKILL {
        return Ok(false);
    }
    if packet == Some(RIDER_SLAM) {
        if let Some(state) = live {
            state.gift.return_at = Some(ctx.actor.locked_until_us.saturating_sub(EXIT_US));
        }
        ctx.scope_primary_capped_aoe_group(RIDER_SLAM, super::TARGET_CAP)?;
        return Ok(true);
    }
    let Some(profile) = packet
        .and_then(Technique::for_packet)
        .and_then(Technique::profile)
    else {
        return Ok(false);
    };
    let at = |offset| {
        ctx.time_us
            .checked_add(offset)
            .ok_or("Devilish Gift deadline overflow")
    };
    if let Some(state) = live {
        state.gift.return_at = Some(at(if profile.packet == TOMATO {
            TOMATO_RETURN_US
        } else {
            ACTIVATE_US + profile.montage_us
        })?);
        if profile.packet == RIDER {
            state.gift.rider = Some(RiderSpin {
                input_at: at(RIDER_INPUT_US)?,
                input_until: at(RIDER_INPUT_END_US)?,
                end_at: at(RIDER_SPIN_END_US)?,
            });
        }
        state.normal_stage = 0;
        state.normal_started_us = None;
        state.skill_followup_until_world_us = None;
    }
    super::sleep_in::on_skill(ctx)?;
    super::support::arm(ctx)?;
    ctx.refresh_buff(
        "lacrimosa.devilish_gift_atk",
        BuffRecipient::SelfActor,
        15_000_000,
        BTreeMap::from([("atk_add".into(), ExactFraction::new(200, 1)?)]),
    )?;

    let first = profile.contacts[0].0;
    match profile.packet {
        TOMATO => {}
        // Spin reads collision event data. Only the slam uses a damage box.
        RIDER => ctx.scope_primary_aoe(RIDER)?,
        _ => {
            ctx.scope_primary_capped_aoe_group(profile.packet, super::TARGET_CAP)?;
        }
    }
    for (index, &(offset, count)) in profile.contacts.iter().enumerate() {
        let time = ctx
            .hit_time_us
            .checked_add(offset - first)
            .ok_or("Devilish Gift contact overflow")?;
        let primary = u8::from(index == 0);
        for _ in primary..count {
            if profile.packet == TOMATO {
                ctx.schedule_native_child_packet(profile.packet, ctx.target_index, time)?;
            } else {
                ctx.schedule_native_capped_aoe_packet(profile.packet, time, super::TARGET_CAP)?;
            }
        }
    }
    Ok(true)
}
