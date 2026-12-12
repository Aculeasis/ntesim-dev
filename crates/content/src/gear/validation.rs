mod deadlines;
use crate::execution::ExecutionLimits;
use crate::simulation::{GameActorConfig, GearProcConfig};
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

fn validate_proc(proc: &GearProcConfig, ctx: &ConfigContext<'_>) -> Result<ProcValidation, String> {
    match proc {
        GearProcConfig::DevilsBloodDamage { .. } => {
            crate::sets::devils_blood::validate_config(proc, ctx)
        }
        GearProcConfig::DiabolosChaosIgnore { .. } => {
            crate::sets::diabolos::validate_config(proc, ctx)
        }
        GearProcConfig::StreetBoxerCrit { .. } => {
            crate::sets::street_boxer::validate_config(proc, ctx)
        }
        GearProcConfig::QuietManorMental { .. } => {
            crate::sets::quiet_manor::validate_config(proc, ctx)
        }
        GearProcConfig::HpSuitMaxHp { .. } => crate::sets::hp_suit::validate_config(proc, ctx),
        GearProcConfig::CrimsonAtk { .. } => crate::sets::crimson::validate_config(proc, ctx),
        GearProcConfig::NorosAtk { .. } => crate::weapons::noros::validate_config(proc, ctx),
        GearProcConfig::BopuDamage { .. } => crate::weapons::bopu::validate_config(proc, ctx),
        GearProcConfig::GoldWool { .. } => crate::weapons::gold_wool::validate_config(proc, ctx),
        GearProcConfig::MotorCandyAtk { .. } => {
            crate::weapons::motor_candy::validate_config(proc, ctx)
        }
        GearProcConfig::ShadowCreedAtk { .. } => {
            crate::sets::shadow_creed::validate_config(proc, ctx)
        }
        GearProcConfig::LostRadianceDefIgnore { .. } => {
            crate::sets::lost_radiance::validate_config(proc, ctx)
        }
        GearProcConfig::KnightCandyCritDamage { .. } => {
            crate::weapons::knight_candy::validate_config(proc, ctx)
        }
        GearProcConfig::OraoraBasicAttackDamage { .. } => {
            crate::weapons::oraora::validate_config(proc, ctx)
        }
        GearProcConfig::BoxingCandyDamage { .. } => {
            crate::weapons::boxing_candy::validate_config(proc, ctx)
        }
        GearProcConfig::ForgottenHpStats { .. } => {
            crate::weapons::forgotten::validate_config(proc, ctx)
        }
        GearProcConfig::KoinoboriStats { .. } => {
            crate::weapons::koinobori::validate_config(proc, ctx)
        }
        GearProcConfig::ApplianceDamage { .. } => {
            crate::weapons::appliance::validate_config(proc, ctx)
        }
        GearProcConfig::ProkaryonDamage { .. } => {
            crate::weapons::prokaryon::validate_config(proc, ctx)
        }
        GearProcConfig::PaperPlaneDamage { .. } => {
            crate::weapons::paper_plane::validate_config(proc, ctx)
        }
        GearProcConfig::WorldrainDamage { .. } => {
            crate::weapons::worldrain::validate_config(proc, ctx)
        }
        GearProcConfig::ButterflyDamage { .. } => {
            crate::weapons::butterfly::validate_config(proc, ctx)
        }
        GearProcConfig::MamenFons { .. } => crate::weapons::mamen::validate_config(proc, ctx),
        GearProcConfig::KiteAtk { .. } => crate::weapons::kite::validate_config(proc, ctx),
        GearProcConfig::WhaleAtk { .. } => crate::weapons::whale::validate_config(proc, ctx),
        GearProcConfig::CrowbarBreak { .. } => crate::weapons::crowbar::validate_config(proc, ctx),
        GearProcConfig::NestBirdGaze { .. } => {
            crate::weapons::nest_bird::validate_config(proc, ctx)
        }
        GearProcConfig::JiaojuanBreak { .. } => {
            crate::weapons::jiaojuan::validate_config(proc, ctx)
        }
        GearProcConfig::SnowmanShieldAtk { .. } => {
            crate::weapons::snowman::validate_config(proc, ctx)
        }
        GearProcConfig::YurenHp { .. } => crate::weapons::yuren::validate_config(proc, ctx),
        GearProcConfig::TuansanlangTeam { .. } => {
            crate::weapons::tuansanlang::validate_config(proc, ctx)
        }
        GearProcConfig::YaodaoParry { .. } => crate::weapons::yaodao::validate_config(proc, ctx),
        GearProcConfig::ThiefCandyDodge { .. } => {
            crate::weapons::thief_candy::validate_config(proc, ctx)
        }
        GearProcConfig::DustbinBreak { .. } => crate::weapons::dustbin::validate_config(proc, ctx),
        GearProcConfig::PoliceRatBoss { .. } => {
            crate::weapons::police_rat::validate_config(proc, ctx)
        }
        GearProcConfig::RoseThorn { .. } => crate::weapons::rose::validate_config(proc, ctx),
        GearProcConfig::TigerTallyAtk { .. } => {
            crate::weapons::tiger_tally::validate_config(proc, ctx)
        }
        GearProcConfig::Nakupeda { .. } => crate::weapons::nakupeda::validate_config(proc, ctx),
        GearProcConfig::BlackBookBreak { .. } => {
            crate::weapons::black_book::validate_config(proc, ctx)
        }
        GearProcConfig::JingmotingyuanCrit { .. } => {
            crate::weapons::jingmotingyuan::validate_config(proc, ctx)
        }
        GearProcConfig::RishiAtk { .. } => crate::weapons::rishi::validate_config(proc, ctx),
        GearProcConfig::Twinbirds { .. } => crate::weapons::twinbirds::validate_config(proc, ctx),
        GearProcConfig::EternalWaltz { .. } => {
            crate::weapons::eternal_waltz::validate_config(proc, ctx)
        }
        GearProcConfig::CastleHealingBonus { .. } => {
            crate::weapons::castle::validate_config(proc, ctx)
        }
        GearProcConfig::WrongGate { .. } => crate::weapons::wrong_gate::validate_config(proc, ctx),
        GearProcConfig::RagingFlames { .. } => {
            crate::weapons::raging_flames::validate_config(proc, ctx)
        }
        GearProcConfig::LunarPhase { .. } => crate::weapons::lunarphase::validate_config(proc, ctx),
        GearProcConfig::DemonBlade { .. } => {
            crate::weapons::demon_blade::validate_config(proc, ctx)
        }
        GearProcConfig::Moon { .. } => crate::weapons::moon::validate_config(proc, ctx),
        GearProcConfig::FarSideMoon { .. } => {
            crate::weapons::far_side_moon::validate_config(proc, ctx)
        }
        GearProcConfig::BlastCandyAtk { .. } => {
            crate::weapons::blast_candy::validate_config(proc, ctx)
        }
        GearProcConfig::ChargeEfficiency { .. } => {
            crate::gear::charge_efficiency::validate_config(proc, ctx)
        }
        GearProcConfig::SpeedyHedgehogTeamAtk { .. } => {
            crate::sets::speedy_hedgehog::validate_config(proc, ctx)
        }
        GearProcConfig::MindRoyaleEnergy { .. } => {
            crate::weapons::mind_royale::validate_config(proc, ctx)
        }
        GearProcConfig::FirefliesCritDamage { .. } => {
            crate::sets::fireflies::validate_config(proc, ctx)
        }
        GearProcConfig::GoodBoyTeamAtk { .. } => {
            crate::weapons::good_boy::validate_config(proc, ctx)
        }
        GearProcConfig::GoldRecord { .. } => {
            crate::weapons::gold_record::validate_config(proc, ctx)
        }
        GearProcConfig::MarchingBeyondTime { .. } => {
            crate::weapons::marching_beyond_time::validate_config(proc, ctx)
        }
        GearProcConfig::BeHappy { .. } => crate::weapons::be_happy::validate_config(proc, ctx),
        GearProcConfig::BitterCake { .. } => crate::weapons::bittercake::validate_config(proc, ctx),
        GearProcConfig::SpiderTeamAtk { .. } => crate::weapons::spider::validate_config(proc, ctx),
        GearProcConfig::BitGame { .. } => crate::weapons::bit_game::validate_config(proc, ctx),
        GearProcConfig::EchoesOnHold { .. } => {
            crate::weapons::echoes_on_hold::validate_config(proc, ctx)
        }
        GearProcConfig::DottedHorizon { .. } => {
            crate::weapons::dotted_horizon::validate_config(proc, ctx)
        }
    }
}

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
