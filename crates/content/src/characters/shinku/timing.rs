use super::{awakenings::State, parameters::PARAMETERS, skill};
use crate::{HypothesisId, simulation::state::ActorRuntime};

const RAGE_NORMAL_RECOVERY: [u64; 5] = [900_776, 1_150_564, 2_000_382, 1_467_221, 966_858];
const NORMAL_CONTINUATION: [u64; 4] = [299_995, 500_002, 900_002, 783_342];
const RAGE_NORMAL_CONTINUATION: [u64; 4] = [333_329, 550_002, 1_333_528, 766_589];

fn skill_normal_gate(rage: bool) -> u64 {
    if rage { 766_776 } else { 842_716 }
}

pub(crate) fn normal_stage(state: &State, now: u64) -> usize {
    let rage = now < state.surging_crimson_until_us;
    let changed_form = matches!(
        state.action,
        Some(Action { montage: Montage::Normal { rage: previous, .. }, .. }) if previous != rage
    );
    if changed_form {
        0
    } else {
        crate::characters::normal::after_gap(state.normal_stage, state.normal_started_us, now)
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Montage {
    Normal { stage: usize, rage: bool, pre: bool },
    Skill { rage: bool },
    Judgment { combo: bool },
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Action {
    pub(crate) start: u64,
    pub(crate) montage: Montage,
}

impl Action {
    pub(crate) fn enters_melee_pre(self, now: u64, rage: bool) -> bool {
        let Montage::Skill { rage: source_rage } = self.montage else {
            return false;
        };
        let Some(progress) = now.checked_sub(self.start) else {
            return false;
        };
        let gate = skill_normal_gate(rage);
        source_rage == rage && (gate..=self.montage.recovery()).contains(&progress)
    }
}

impl Montage {
    pub(crate) fn normal(state: &State, now: u64) -> Self {
        let rage = now < state.surging_crimson_until_us;
        let stage = normal_stage(state, now);
        let pre = state
            .action
            .is_some_and(|action| action.enters_melee_pre(now, rage));
        Self::Normal { stage, rage, pre }
    }

    pub(crate) fn recovery(self) -> u64 {
        match self {
            Self::Normal {
                rage: false,
                pre: true,
                ..
            } => 1_100_763,
            Self::Normal {
                rage: true,
                pre: true,
                ..
            } => 950_479,
            Self::Normal {
                stage,
                rage: false,
                pre: false,
            } => PARAMETERS.normal_recoveries_us[stage],
            Self::Normal {
                stage,
                rage: true,
                pre: false,
            } => RAGE_NORMAL_RECOVERY[stage],
            Self::Skill { rage: false } => PARAMETERS.skill_recovery_us,
            Self::Skill { rage: true } => PARAMETERS.skill_rage_recovery_us,
            Self::Judgment { combo: false } => PARAMETERS.judgment_first_recovery_us,
            Self::Judgment { combo: true } => PARAMETERS.judgment_combo_recovery_us,
        }
    }

    fn normal_gate(self) -> Option<(u64, bool)> {
        match self {
            Self::Normal {
                rage: true,
                pre: true,
                ..
            } => Some((383_513, true)),
            Self::Normal { stage, rage, .. } => {
                let gates = if rage {
                    RAGE_NORMAL_CONTINUATION
                } else {
                    NORMAL_CONTINUATION
                };
                gates.get(stage).map(|&gate| (gate, rage))
            }
            Self::Skill { rage } => Some((skill_normal_gate(rage), rage)),
            Self::Judgment { .. } => None,
        }
    }

    fn switch_or_dash(self, ability: &str) -> Option<u64> {
        // Earlier source releases for Dash and unbound switches remain the
        // existing fallback. The general ability window does not grant a swap.
        match self {
            Self::Normal {
                stage, rage: false, ..
            } => Some([266_727, 433_581, 1_133_364, 733_340, 783_342][stage]),
            Self::Normal {
                stage, rage: true, ..
            } => Some([334_167, 358_173, 899_877, 483_600, 783_342][stage]),
            Self::Skill { rage: false } => Some(849_971),
            Self::Skill { rage: true } => Some(816_811),
            // BP_CantChangePlayerNS extends through both Judgment montages.
            // Use the finite montage end if no later input ends this action.
            Self::Judgment { combo: false } if ability == "switch_actor" => Some(2_916_667),
            Self::Judgment { combo: true } if ability == "switch_actor" => Some(3_083_333),
            Self::Judgment { .. } => None,
        }
    }

    fn model(self) -> HypothesisId {
        match self {
            Self::Normal { .. } => skill::CHAIN_HYPOTHESIS_ID,
            Self::Skill { .. } => skill::SKILL_PACKETS_HYPOTHESIS_ID,
            Self::Judgment { .. } => skill::DIRECT_FOLLOWUP_INPUTS_HYPOTHESIS_ID,
        }
    }
}

pub(crate) fn recovery_lock(
    actor: &ActorRuntime,
    ability: &str,
    now: u64,
) -> Option<(u64, HypothesisId)> {
    let state = actor.character.shinku().ok()?;
    let action = state.action?;
    if action.start != actor.last_action_start_us {
        return None;
    }
    let montage = action.montage;
    // Keep the projection of this action's recovery after shared pauses.
    let anchor = actor.locked_until_us.checked_sub(montage.recovery())?;
    let deadline = match ability {
        "GA_Shinku_Melee" => {
            let (gate, rage) = montage.normal_gate()?;
            let deadline = anchor.checked_add(gate)?;
            if rage != (now.max(deadline) < state.surging_crimson_until_us) {
                return None;
            }
            deadline
        }
        "dash" | "switch_actor" => anchor.checked_add(montage.switch_or_dash(ability)?)?,
        _ => return None,
    };
    Some((deadline, montage.model()))
}

pub(crate) fn skill_swap_deadline(actor: &ActorRuntime) -> Option<u64> {
    let action = actor.character.shinku().ok()?.action?;
    let Montage::Skill { rage } = action.montage else {
        return None;
    };
    let swap_us = if rage { 816_811 } else { 849_972 };
    actor
        .locked_until_us
        .checked_sub(action.montage.recovery().saturating_sub(swap_us))
}
