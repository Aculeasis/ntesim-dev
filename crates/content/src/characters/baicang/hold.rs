//! Release-triggered held inputs; owner state, never caller packet IDs, selects the branch.
use crate::runtime_api::NormalActionOverride;
use crate::simulation::{GameHoldInput, state::ActorRuntime};

pub(crate) const THRESHOLD_US: u64 = 200_000;
pub(crate) const MAX_RECOVERY_US: u64 = 1_481_224;

pub(crate) fn validate_hold(
    ctx: &crate::runtime_api::HeldAbilityContext<'_>,
) -> Result<(), String> {
    let crate::runtime_api::HeldAbilityContext {
        request,
        command: index,
        input,
        metadata,
        timestamp_us,
        ..
    } = *ctx;
    let metadata = metadata.ok_or("hold packet metadata missing")?;
    if metadata.action.ability_id != "GA_Cang_Melee"
        || metadata.packet.damage_effect_id != "GE_Player_Cang_Melee1_Damage"
        || request.plunge_inputs.contains_key(&index)
    {
        return Err(format!(
            "hold_inputs index {index} has no supported owner Normal binding"
        ));
    }
    if input.moving && input.duration_us < THRESHOLD_US {
        return Err("movement intent requires a Baicang heavy hold".into());
    }
    timestamp_us
        .checked_add(input.duration_us)
        .and_then(|time| time.checked_add(MAX_RECOVERY_US))
        .ok_or("Baicang hold deadline overflow")?;
    Ok(())
}

pub(crate) fn replacement(
    actor: &ActorRuntime,
    input: GameHoldInput,
    now: u64,
) -> Result<Option<NormalActionOverride>, String> {
    if input.duration_us < THRESHOLD_US {
        return Ok(None);
    }
    let crate::characters::RuntimeState::Baicang(state) = &actor.character else {
        return Err("unsupported held-input owner".into());
    };
    let after_dodge = state.heavy_dodge_until_us > now;
    let stage = if state
        .normal_started_us
        .is_some_and(|previous| now.saturating_sub(previous) <= 2_000_000)
    {
        state.normal_stage
    } else {
        0
    };
    let vertical = if after_dodge {
        input.moving
    } else if input.moving {
        return Err("Baicang moving heavy requires a preceding admitted dash".into());
    } else {
        match stage {
            1 | 2 => false,
            3 => true,
            _ => {
                return Err(
                    "Baicang heavy requires Normal1/2/3 or a preceding admitted dash".into(),
                );
            }
        }
    };
    Ok(Some(NormalActionOverride {
        packet: if vertical {
            super::branches::BRANCH2_PACKET
        } else {
            super::branches::BRANCH1_PACKET
        },
        role: None,
        model: super::branches::HYPOTHESIS_ID,
        timing: None,
    }))
}
