use super::{ID, State};
use crate::runtime_api::{DamageContext, HitModifiers};
use crate::simulation::{
    ExactFraction, GameActorConfig,
    state::{TimedBuffDeclaration, apply_timed_buff},
};
use ntesim_core::buffs::dispatch::{BuffManager, BuffRecipient, BuffStackingScope};
use ntesim_data::native_damage::nitsa::Curve;
use std::collections::BTreeMap;

#[derive(Clone, Copy)]
pub(super) struct Effect {
    id: &'static str,
    stat: &'static str,
    basis_points: u32,
    duration_s: u64,
    limit: u32,
}

const fn effect(
    id: &'static str,
    stat: &'static str,
    basis_points: u32,
    duration_s: u64,
    limit: u32,
) -> Effect {
    Effect {
        id,
        stat,
        basis_points,
        duration_s,
        limit,
    }
}

pub(super) const HYPEREMPATHY: Effect = effect("nitsa.hyperempathy", "atk_percent", 750, 30, 1);
pub(super) const AWAKENING_SIX: Effect = effect("nitsa.a6_attack", "atk_percent", 2000, 30, 1);
pub(super) const CHECKMATE: [Effect; 3] = [
    effect("nitsa.checkmate_atk", "atk_percent", 750, 20, 1),
    effect("nitsa.checkmate_crit", "crit_damage_bonus", 1000, 20, 1),
    effect("nitsa.checkmate_mental", "mental_damage_bonus", 1200, 20, 1),
];
pub(super) const FRACTURED: Effect = effect(
    "nitsa.fractured_psyche",
    "damage_bonus:ECharacterElementType::CHARACTER_ELEMENT_TYPE_PSYCHE",
    800,
    30,
    3,
);
pub(super) const ULTIMATE_CRIT: Effect = effect("nitsa.r6_crit", "crit_damage_bonus", 1000, 30, 5);
pub(super) const DEFENSE: Effect = effect("nitsa.a5_defense", "def_percent", 1000, 20, 3);
const DAMAGE: Effect = effect("nitsa.a4_damage", "damage_bonus", 400, 30, 5);

pub(super) struct OwnerBuffs<'a> {
    buffs: &'a mut BuffManager,
    owner: usize,
    world: u64,
}

impl<'a> OwnerBuffs<'a> {
    pub(super) fn new(buffs: &'a mut BuffManager, owner: usize, world: u64) -> Self {
        Self {
            buffs,
            owner,
            world,
        }
    }

    pub(super) fn apply(&mut self, effect: Effect, count: u8) -> Result<(), String> {
        for _ in 0..u32::from(count).min(effect.limit) {
            let mut buff = TimedBuffDeclaration::reset(
                effect.id,
                ID,
                BuffRecipient::SelfActor,
                effect.duration_s * 1_000_000,
                BuffStackingScope::PerSource,
                BTreeMap::from([(
                    effect.stat.into(),
                    ExactFraction::new(effect.basis_points.into(), 10_000)?,
                )]),
            );
            buff.max_stacks = effect.limit;
            apply_timed_buff(self.buffs, buff, self.owner, self.world)?;
        }
        Ok(())
    }

    pub(super) fn on_grant(&mut self, config: &GameActorConfig, gain: u8) -> Result<(), String> {
        if config.awakening.has_effect(4) {
            self.apply(DAMAGE, gain)?;
        }
        Ok(())
    }
}

fn ratio(curve: Curve, index: usize, count: u8) -> Result<ExactFraction, String> {
    let bp = curve.basis_points(index as u32 + 1)?;
    ExactFraction::new(u128::from(bp) * u128::from(count), 10_000)
}

pub(super) fn damage(
    ctx: &DamageContext<'_>,
    mut value: HitModifiers,
) -> Result<HitModifiers, String> {
    let state = ctx.actor.character.nitsa()?;
    let awakening = &ctx.config.awakening;
    let resonance = awakening.has_resonance_3();
    let skill = state.skill_coordinate;
    let burst = state.burst_coordinate;
    let count = state.checkmate.map_or(0, |(_, stacks)| stacks);
    match ctx.damage_effect_id {
        "GE_Player_Nitsa_SuperSkill_End_4_Damage_Ex" => {
            value = value.add_ratio(ratio(Curve::Checkmate, skill, count)?)?;
            if awakening.has_effect(3) {
                value = value.add_ratio(ratio(Curve::A3Checkmate, skill, count)?)?;
            }
        }
        "GE_Player_Nitsa_Level3_Qiantai_1_Damage" => {
            value = value.add_ratio(ratio(Curve::A3SingleTarget, skill, count)?)?;
        }
        "GE_Player_Nitsa_Blur_1_Damage" if awakening.has_effect(3) => {
            value = value.add_ratio(ratio(Curve::A3FracturedPsyche, skill, 1)?)?;
        }
        "GE_Player_Nitsa_UltraSkill_Damage" | "GE_Player_Nitsa_UltraSkill_Damage1" => {
            if resonance {
                let curve = if ctx.damage_effect_id == "GE_Player_Nitsa_UltraSkill_Damage1" {
                    Curve::ResonanceUltimateFinal
                } else {
                    Curve::ResonanceUltimate
                };
                value = value.add_ratio(ratio(curve, burst, 1)?)?;
            }
            value = ignore(value, state.burst_self)?;
        }
        "GE_Player_Nitsa_UltraSkill_PsycheDamage" => {
            value = enhanced(
                value,
                state,
                state.burst_self,
                Curve::UltimateHun,
                resonance.then_some(Curve::ResonanceUltimateHun),
            )?;
        }
        "GE_Player_Nitsa_UltraSkill_PsychicallyDamage" => {
            value = enhanced(
                value,
                state,
                state.burst_resolve,
                Curve::UltimateXingling,
                resonance.then_some(Curve::ResonanceUltimateXingling),
            )?;
        }
        _ => {}
    }
    Ok(value)
}

fn ignore(value: HitModifiers, stacks: u8) -> Result<HitModifiers, String> {
    value.add_resistance_reduction(ExactFraction::new(stacks.into(), 25)?)
}

fn enhanced(
    mut value: HitModifiers,
    state: &State,
    stacks: u8,
    curve: Curve,
    bonus: Option<Curve>,
) -> Result<HitModifiers, String> {
    value = value.add_ratio(ratio(curve, state.burst_coordinate, stacks)?)?;
    if let Some(extra) = bonus {
        value = value.add_ratio(ratio(extra, state.burst_coordinate, stacks)?)?;
    }
    ignore(value, stacks)
}
