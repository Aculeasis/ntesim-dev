//! Offsets in microseconds on the release montage profiles.
use super::{BRANCH, BURST, MELEE, MODEL, PLUNGE, RIPOSTE, SKILL, SUPPORT_ABILITY};
use crate::simulation::state::ActorRuntime;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Normal(usize),
    Branch,
    Plunge,
    Riposte,
    Skill,
    Burst,
    Support,
}

use Kind::*;

#[derive(Clone, Copy, Debug)]
pub(super) struct Window {
    pub(super) kind: Kind,
    pub(super) command: usize,
    pub(super) start: u64,
}

#[derive(Clone, Copy)]
pub(super) struct Gates {
    pub(super) recovery: u64,
    pub(super) next_normal: u64,
    pub(super) jump: u64,
    pub(super) movement: u64,
    pub(super) ability: u64,
    pub(super) swap: u64,
}

const fn gates(
    recovery: u64,
    next_normal: u64,
    jump: u64,
    movement: u64,
    ability: u64,
    swap: u64,
) -> Gates {
    Gates {
        recovery,
        next_normal,
        jump,
        movement,
        ability,
        swap,
    }
}

pub(super) const NORMAL: [Gates; 5] = [
    gates(550_022, 216_614, 316_969, 550_017, 783_467, 550_022),
    gates(749_988, 383_325, 550_995, 900_128, 1_116_888, 749_988),
    gates(1_666_503, 516_811, 617_300, 750_046, 1_100_025, 1_666_503),
    gates(
        1_601_257, 1_150_067, 1_200_656, 1_601_257, 2_850_235, 1_601_257,
    ),
    gates(1_000_417, 1_000_417, 521_466, 1_000_383, 618_516, 1_000_417),
];

pub(super) const BRANCH_GATES: Gates =
    gates(1_338_051, 1_338_051, 517_183, 666_912, 666_912, 1_338_051);
pub(super) const PLUNGE_GATES: Gates = gates(450_258, 450_258, 233_998, 450_320, 333_563, 450_258);
pub(super) const RIPOSTE_GATES: Gates = gates(833_445, 376_790, 0, 844_373, 844_373, 833_445);
pub(super) const SKILL_GATES: Gates = gates(
    1_702_829, 1_702_829, 1_250_056, 1_702_463, 1_500_846, 1_702_829,
);
pub(super) const BURST_GATES: Gates = gates(
    5_000_707, 5_000_707, 5_000_688, 5_000_688, 5_000_688, 4_660_960,
);
pub(super) const SUPPORT_GATES: Gates = gates(
    1_400_061, 1_400_061, 1_400_119, 1_400_119, 1_400_119, 1_189_169,
);

pub(super) const HOLD_WINDOWS: [(u64, u64); 5] = [
    (200_000, 1_000_000),
    (550_000, 1_000_000),
    (700_000, 1_500_000),
    (1_300_000, 2_000_000),
    (600_000, 1_200_000),
];

impl Kind {
    pub(super) const fn gates(self) -> Gates {
        match self {
            Normal(stage) => NORMAL[stage],
            Branch => BRANCH_GATES,
            Plunge => PLUNGE_GATES,
            Riposte => RIPOSTE_GATES,
            Skill => SKILL_GATES,
            Burst => BURST_GATES,
            Support => SUPPORT_GATES,
        }
    }
}

pub(crate) fn gate(
    actor: &ActorRuntime,
    next: &str,
    now: u64,
) -> Option<(u64, crate::HypothesisId)> {
    let active = actor.character.exe().ok()?.action?;
    let gates = active.kind.gates();
    let progress = match next {
        "jump" => gates.jump,
        crate::characters::redirect_swap::INPUT if active.kind == Skill => 1_250_056,
        "dash" | "move" => gates.movement,
        "switch_actor" => gates.swap,
        SKILL if active.kind == Riposte => 0,
        SKILL | BURST => gates.ability.min(gates.recovery),
        MELEE => gates.next_normal,
        _ => return None,
    };
    let deadline = active.start.saturating_add(progress);
    if now >= actor.locked_until_us && now >= deadline {
        return None;
    }
    Some((deadline, MODEL))
}

pub(crate) fn held_gate(actor: &ActorRuntime) -> Option<(u64, crate::HypothesisId)> {
    let active = actor.character.exe().ok()?.action?;
    let Normal(stage) = active.kind else {
        return None;
    };
    Some((
        active.start.saturating_add(HOLD_WINDOWS[stage].0 + 1),
        MODEL,
    ))
}

pub(super) fn cancel(
    actor_index: usize,
    action: Window,
    queue: &mut crate::simulation::timer_queue::EventQueue,
    now: u64,
) {
    use crate::simulation::events::GameEventData;
    queue.retain(|event| {
        if event.time_us <= now {
            return true;
        }
        match &event.data {
            GameEventData::HitDelivery {
                actor_index: owner,
                command_index,
                damage_effect_id,
                ..
            } => {
                *owner != actor_index
                    || *command_index != action.command
                    || super::is_echo(damage_effect_id)
                    || action.kind == Burst
            }
            GameEventData::Content(crate::callbacks::ContentEvent::Exe(event)) => {
                !event.is_pending_input(actor_index, action.command)
            }
            _ => true,
        }
    });
}

pub(super) fn basic_kind(effect: &str, stage: usize) -> Kind {
    match effect {
        BRANCH => Branch,
        PLUNGE => Plunge,
        RIPOSTE => Riposte,
        _ => Normal(stage),
    }
}

pub(crate) fn public_timing(ability: &str) -> Option<(u64, u64, u64)> {
    Some(match ability {
        MELEE => (216_613, NORMAL[0].recovery, 0),
        SKILL => (250_138, SKILL_GATES.recovery, super::REDIRECT_CD),
        BURST => (3_150_402, BURST_GATES.recovery, 20_000_000),
        SUPPORT_ABILITY => (999_844, SUPPORT_GATES.recovery, 0),
        _ => return None,
    })
}
