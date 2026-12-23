use super::GearProcConfig;

pub(crate) struct DeadlineContext<'a> {
    pub action: &'a crate::simulation::metadata::ActionMetadata,
    pub time_us: u64,
    pub hit_delay_us: u64,
    pub action_index: usize,
}

pub(crate) fn validate_action_deadlines(
    procs: &[GearProcConfig],
    action: &crate::simulation::metadata::ActionMetadata,
    t: u64,
    hit_delay_us: u64,
    i: usize,
) -> Result<(), String> {
    let ctx = DeadlineContext {
        action,
        time_us: t,
        hit_delay_us,
        action_index: i,
    };
    for proc in procs {
        match proc {
            GearProcConfig::JingmotingyuanCrit { duration_us, .. }
            | GearProcConfig::ThiefCandyDodge { duration_us, .. } => {
                validate_cast_deadline(&ctx, *duration_us)?
            }
            GearProcConfig::ShadowCreedAtk { duration_us, .. }
            | GearProcConfig::FarSideMoon { duration_us, .. } => {
                if ctx.action.input_role
                    == Some(crate::simulation::metadata::InputActionRole::RedirectSkill)
                {
                    validate_cast_deadline(&ctx, *duration_us)?;
                }
            }
            GearProcConfig::FirefliesCritDamage { duration_us, .. }
            | GearProcConfig::LonePawn { duration_us, .. }
            | GearProcConfig::Moon { duration_us, .. }
            | GearProcConfig::DemonBlade { duration_us, .. }
            | GearProcConfig::OraoraBasicAttackDamage { duration_us, .. } => {
                validate_delivery_deadline(&ctx, *duration_us)?
            }
            GearProcConfig::LostRadianceDefIgnore { duration_us, .. }
            | GearProcConfig::SpeedyHedgehogTeamAtk { duration_us, .. }
            | GearProcConfig::Twinbirds { duration_us, .. }
            | GearProcConfig::RagingFlames { duration_us, .. }
            | GearProcConfig::GoodBoyTeamAtk { duration_us, .. }
            | GearProcConfig::BlastCandyAtk { duration_us, .. }
            | GearProcConfig::LunarPhase { duration_us, .. }
            | GearProcConfig::SpiderTeamAtk { duration_us, .. }
            | GearProcConfig::EternalWaltz { duration_us, .. } => {
                if ctx.action.input_role
                    == Some(crate::simulation::metadata::InputActionRole::Ultimate)
                {
                    validate_cast_deadline(&ctx, *duration_us)?;
                }
            }
            GearProcConfig::NorosAtk {
                duration_us,
                cooldown_us,
                ..
            } => crate::weapons::noros::validate_deadline(&ctx, duration_us, cooldown_us)?,
            GearProcConfig::BopuDamage {
                duration_us,
                cooldown_us,
                ..
            } => crate::weapons::bopu::validate_deadline(&ctx, duration_us, cooldown_us)?,
            GearProcConfig::BeHappy { cooldown_us, .. } => {
                crate::weapons::be_happy::validate_deadline(&ctx, cooldown_us)?
            }
            GearProcConfig::BitterCake { duration_us, .. } => {
                crate::weapons::bittercake::validate_deadline(&ctx, duration_us)?
            }
            GearProcConfig::CastleHealingBonus { duration_us, .. } => {
                crate::weapons::castle::validate_deadline(&ctx, duration_us)?
            }
            GearProcConfig::WrongGate { duration_us, .. } => {
                crate::weapons::wrong_gate::validate_deadline(&ctx, duration_us)?
            }
            GearProcConfig::QuietManorMental { duration_us, .. } => {
                crate::sets::quiet_manor::validate_deadline(&ctx, duration_us)?
            }
            GearProcConfig::HpSuitMaxHp { duration_us, .. } => {
                crate::sets::hp_suit::validate_deadline(&ctx, duration_us)?
            }
            GearProcConfig::CrimsonAtk { duration_us, .. } => {
                crate::sets::crimson::validate_deadline(&ctx, duration_us)?
            }

            GearProcConfig::GoldWool { duration_us, .. } => {
                crate::weapons::gold_wool::validate_deadline(&ctx, duration_us)?
            }
            GearProcConfig::MindRoyaleEnergy { cooldown_us, .. } => {
                crate::weapons::mind_royale::validate_deadline(&ctx, cooldown_us)?
            }

            GearProcConfig::DottedHorizon { duration_us, .. } => {
                t.checked_add(hit_delay_us)
                    .and_then(|hit| hit.checked_add(*duration_us))
                    .ok_or_else(|| format!("action {i} Dotted Horizon deadline overflow"))?;
            }
            GearProcConfig::EchoesOnHold {
                cosmos_penetration_duration_us,
                ..
            } => crate::weapons::echoes_on_hold::validate_deadline(
                &ctx,
                cosmos_penetration_duration_us,
            )?,
            GearProcConfig::KnightCandyCritDamage { duration_us, .. } => {
                crate::weapons::knight_candy::validate_deadline(&ctx, duration_us)?
            }

            GearProcConfig::GoldRecord { duration_us, .. } => {
                crate::weapons::gold_record::validate_deadline(&ctx, duration_us)?
            }
            GearProcConfig::MarchingBeyondTime {
                def_ignore_duration_us,
                ..
            } => crate::weapons::marching_beyond_time::validate_deadline(
                &ctx,
                def_ignore_duration_us,
            )?,

            GearProcConfig::TigerTallyAtk { .. } => {
                crate::weapons::tiger_tally::validate_deadline(&ctx, proc)?
            }
            GearProcConfig::Nakupeda {
                cooldown_us,
                shield_duration_us,
                ..
            } if action.input_role
                == Some(crate::simulation::metadata::InputActionRole::Ultimate) =>
            {
                validate_cast_deadline(&ctx, *cooldown_us)?;
                validate_cast_deadline(&ctx, *shield_duration_us)?;
            }

            GearProcConfig::DustbinBreak {
                duration_us,
                cooldown_us,
                ..
            } => crate::weapons::dustbin::validate_deadline(&ctx, duration_us, cooldown_us)?,
            GearProcConfig::RoseThorn {
                duration_us,
                broken_extension_us,
                ..
            } => crate::weapons::rose::validate_deadline(&ctx, duration_us, broken_extension_us)?,
            GearProcConfig::WorldrainDamage { duration_us, .. } => {
                crate::weapons::worldrain::validate_deadline(&ctx, duration_us)?
            }
            GearProcConfig::ApplianceDamage { .. }
            | GearProcConfig::BitGame { .. }
            | GearProcConfig::BoxingCandyDamage { .. }
            | GearProcConfig::ForgottenHpStats { .. }
            | GearProcConfig::KoinoboriStats { .. }
            | GearProcConfig::MotorCandyAtk { .. }
            | GearProcConfig::PaperPlaneDamage { .. }
            | GearProcConfig::ProkaryonDamage { .. }
            | GearProcConfig::ButterflyDamage { .. }
            | GearProcConfig::MamenFons { .. }
            | GearProcConfig::KiteAtk { .. }
            | GearProcConfig::WhaleAtk { .. }
            | GearProcConfig::CrowbarBreak { .. }
            | GearProcConfig::NestBirdGaze { .. }
            | GearProcConfig::JiaojuanBreak { .. }
            | GearProcConfig::SnowmanShieldAtk { .. }
            | GearProcConfig::YurenHp { .. }
            | GearProcConfig::TuansanlangTeam { .. }
            | GearProcConfig::YaodaoParry { .. }
            | GearProcConfig::PoliceRatBoss { .. }
            | GearProcConfig::RishiAtk { .. }
            | GearProcConfig::Nakupeda { .. }
            | GearProcConfig::BlackBookBreak { .. }
            | GearProcConfig::ChargeEfficiency { .. }
            | GearProcConfig::DevilsBloodDamage { .. }
            | GearProcConfig::DiabolosChaosIgnore { .. }
            | GearProcConfig::StreetBoxerCrit { .. } => {}
        }
    }
    Ok(())
}

pub(crate) fn validate_cast_deadline(
    ctx: &DeadlineContext<'_>,
    duration_us: u64,
) -> Result<(), String> {
    ctx.time_us
        .checked_add(duration_us)
        .ok_or_else(|| format!("action {} gear proc deadline overflow", ctx.action_index))?;
    Ok(())
}

pub(crate) fn validate_delivery_deadline(
    ctx: &DeadlineContext<'_>,
    duration_us: u64,
) -> Result<(), String> {
    ctx.time_us
        .checked_add(ctx.hit_delay_us)
        .and_then(|hit| hit.checked_add(duration_us))
        .ok_or_else(|| format!("action {} gear proc deadline overflow", ctx.action_index))?;
    Ok(())
}
