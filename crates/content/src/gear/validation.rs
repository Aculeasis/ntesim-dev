mod deadlines;
use crate::execution::ExecutionLimits;
use crate::simulation::{ExactFraction, GameActorConfig, GearProcConfig};
pub(crate) use deadlines::*;

pub(crate) struct ConfigContext<'a> {
    pub actor: &'a GameActorConfig,
    pub actor_index: usize,
    pub limits: &'a ExecutionLimits,
}

pub(crate) struct ProcValidation {
    pub kind: &'static str,
    pub duration_us: u64,
}

// Preserve validation order: equipped identity, ratios, then ordered scalar
// checks. Deadline contributions are explicit: not every cooldown extends one.
macro_rules! proc_validators {
    (
        weapons {
            $($variant:ident { $($field:ident),* $(,)? } => {
                $weapon:literal, $label:literal, $kind:literal;
                [$($ratio:ident),* $(,)?]; $duration:expr;
                $($invalid:expr => $message:literal;)*
            })*
        }
        custom { $($custom:ident => $validator:path;)* }
    ) => {
        pub(crate) fn validate_proc(
            proc: &GearProcConfig,
            ctx: &ConfigContext<'_>,
        ) -> Result<ProcValidation, String> {
            match proc {
                $(GearProcConfig::$variant { $($field),* } => {
                    if !ctx.actor.weapon_id.eq_ignore_ascii_case($weapon) {
                        return Err(format!(
                            "actor {} {} proc requires equipped {}",
                            ctx.actor_index, $label, $weapon,
                        ));
                    }
                    $(ExactFraction::from_ratio(*$ratio)?;)*
                    $(if $invalid {
                        return Err($message.into());
                    })*
                    Ok(ProcValidation { kind: $kind, duration_us: $duration })
                })*
                $(GearProcConfig::$custom { .. } => $validator(proc, ctx),)*
            }
        }
    }
}

crate::weapons::validation::with_weapon_validators!(proc_validators, {
    DevilsBloodDamage => crate::sets::devils_blood::validate_config;
    DiabolosChaosIgnore => crate::sets::diabolos::validate_config;
    StreetBoxerCrit => crate::sets::street_boxer::validate_config;
    QuietManorMental => crate::sets::quiet_manor::validate_config;
    HpSuitMaxHp => crate::sets::hp_suit::validate_config;
    CrimsonAtk => crate::sets::crimson::validate_config;
    ShadowCreedAtk => crate::sets::shadow_creed::validate_config;
    LostRadianceDefIgnore => crate::sets::lost_radiance::validate_config;
    ChargeEfficiency => crate::gear::charge_efficiency::validate_config;
    SpeedyHedgehogTeamAtk => crate::sets::speedy_hedgehog::validate_config;
    FirefliesCritDamage => crate::sets::fireflies::validate_config;
    BoxingCandyDamage => crate::weapons::boxing_candy::validate_config;
    EchoesOnHold => crate::weapons::echoes_on_hold::validate_config;
    DottedHorizon => crate::weapons::dotted_horizon::validate_config;
    GoodBoyTeamAtk => crate::weapons::good_boy::validate_config;
    MamenFons => crate::weapons::mamen::validate_config;
    MindRoyaleEnergy => crate::weapons::mind_royale::validate_config;
    Nakupeda => crate::weapons::nakupeda::validate_config;
    NestBirdGaze => crate::weapons::nest_bird::validate_config;
    RishiAtk => crate::weapons::rishi::validate_config;
    TuansanlangTeam => crate::weapons::tuansanlang::validate_config;
    YaodaoParry => crate::weapons::yaodao::validate_config;
});

pub(crate) fn validate_config(
    actor: &GameActorConfig,
    i: usize,
    relative_duration_us: u64,
    limits: &ExecutionLimits,
) -> Result<(), String> {
    let ctx = ConfigContext {
        actor,
        actor_index: i,
        limits,
    };
    let mut seen = std::collections::BTreeSet::new();
    for proc in &actor.gear_procs {
        let validation = validate_proc(proc, &ctx)?;
        if !seen.insert(validation.kind) {
            return Err(format!(
                "actor {i} duplicates gear proc {}",
                validation.kind
            ));
        }
        relative_duration_us
            .checked_add(validation.duration_us)
            .ok_or("gear proc deadline overflow")?;
    }
    Ok(())
}
