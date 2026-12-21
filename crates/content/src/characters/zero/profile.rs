//! Both profiles use Zero's canonical actions and talent coordinates.
//! The native effect and GAName of every delivered packet remain variant-specific.
use crate::runtime_api::SupportEntry;
use crate::simulation::{GameActorConfig, ZeroGender, state::ActorRuntime};

pub(super) struct Normal {
    pub hits: &'static [(&'static str, u64)],
    pub next: Option<(u64, u64)>,
    pub any_skill: u64,
    pub jump: u64,
}

pub(super) struct Profile {
    pub normals: [Normal; 5],
    pub skill: [(&'static str, u64); 4],
    pub skill_recovery: u64,
    pub skill_jump: u64,
    pub extra: [&'static str; 2],
    pub burst: [&'static str; 4],
    pub support: SupportEntry,
    pub riposte: &'static str,
    pub riposte_impact: u64,
    pub plunge: &'static str,
    pub plunge_recovery: u64,
    pub release: super::super::cinematics::Release,
}

impl Profile {
    pub fn primary(&self, ability: &str) -> Option<&'static str> {
        match ability {
            "GA_Female046_Melee" => Some(self.normals[0].hits[0].0),
            "GA_Female046_Skill" => Some(self.skill[0].0),
            "GA_Female046_UltraSkill" => Some(self.burst[0]),
            "GA_Female046_QTE" => Some(self.support.damage_effect_id),
            _ => None,
        }
    }

    pub fn owns(&self, ability: &str, packet: &str) -> bool {
        match ability {
            "GA_Female046_Melee" => {
                packet == self.riposte
                    || packet == self.plunge
                    || self
                        .normals
                        .iter()
                        .any(|stage| stage.hits.iter().any(|hit| hit.0 == packet))
            }
            "GA_Female046_Skill" => {
                self.extra.contains(&packet) || self.skill.iter().any(|hit| hit.0 == packet)
            }
            "GA_Female046_UltraSkill" => self.burst.contains(&packet),
            "GA_Female046_QTE" => {
                packet == self.support.damage_effect_id
                    || self.support.extra_damage_effects.contains(&packet)
            }
            _ => false,
        }
    }
}

pub(super) fn profile(gender: ZeroGender) -> &'static Profile {
    match gender {
        ZeroGender::Male => &MALE,
        ZeroGender::Female => &FEMALE,
    }
}

pub(super) fn build(config: &GameActorConfig) -> &'static Profile {
    profile(config.gender.unwrap_or_default())
}

pub(super) fn runtime(actor: &ActorRuntime) -> &'static Profile {
    let crate::characters::RuntimeState::Zero(state) = &actor.character else {
        unreachable!("Zero action requires Zero runtime state")
    };
    profile(state.gender)
}

// Montage coordinates in microseconds at rate one. Next Normal opens at
// BP_JumpSection + nFrame/60 and closes at the exclusive EndLink.
pub(super) const MALE: Profile = Profile {
    normals: [
        Normal {
            hits: &[("GE_Player_Female046_Melee1_Damage", 216_710)],
            next: Some((282_772, 1_010_043)),
            any_skill: 998_012,
            jump: 281_968,
        },
        Normal {
            hits: &[
                ("GE_Player_Female046_Melee2_1_Damage", 183_794),
                ("GE_Player_Female046_Melee2_Damage", 448_747),
            ],
            next: Some((482_540, 1_516_840)),
            any_skill: 1_500_388,
            jump: 215_478,
        },
        Normal {
            hits: &[
                ("GE_Player_Female046_Melee3_Damage", 225_518),
                ("GE_Player_Female046_Melee4_Damage", 627_435),
                ("GE_Player_Female046_Melee5_Damage", 683_472),
            ],
            next: Some((764_884, 1_761_917)),
            any_skill: 1_750_381,
            jump: 716_334,
        },
        Normal {
            hits: &[
                ("GE_Player_Female046_Melee6_Damage", 266_853),
                ("GE_Player_Female046_Melee7_Damage", 460_393),
            ],
            next: Some((750_262, 2_510_935)),
            any_skill: 2_497_885,
            jump: 634_539,
        },
        Normal {
            hits: &[("GE_Player_Female046_Melee8_Damage", 524_522)],
            next: None,
            any_skill: 916_762,
            jump: 566_360,
        },
    ],
    skill: [
        ("GE_Player_Female046_Skill1_Damage", 147_581),
        ("GE_Player_Female046_Skill2_Damage", 265_589),
        ("GE_Player_Female046_Skill3_Damage", 382_343),
        ("GE_Player_Female046_Skill4_Damage", 1_131_924),
    ],
    skill_recovery: 1_640_747,
    skill_jump: 1_640_747,
    extra: [
        "GE_Player_Female046_Skill_Kill_Damage_lv1",
        "GE_Player_Female046_Skill_Kill_Damage_lv2",
    ],
    burst: [
        "GE_Player_Female046_UltraSkill1_Damage",
        "GE_Player_Female046_UltraSkill2_Damage",
        "GE_Player_Female046_UltraSkill3_Damage",
        "GE_Player_Female046_UltraSkill4_Damage",
    ],
    support: SupportEntry {
        ability_id: "GA_Female046_QTE",
        damage_effect_id: "GE_Player_Female046_QTE1_Damage",
        hit_delay_us: 100_000,
        recovery_us: 600_000,
        extra_damage_effects: &["GE_Player_Female046_QTE2_Damage"],
    },
    riposte: "GE_Player_Female046_PerfectEvadeAttack_Damage",
    riposte_impact: 217_569,
    plunge: "GE_Player_Female046_AirAttack_Damage",
    plunge_recovery: 216_592,
    release: super::super::cinematics::Release::Notify {
        progress_us: 4_167_317,
        montage: "char_m_skill_utraskill_Montage",
    },
};

pub(super) const FEMALE: Profile = Profile {
    normals: [
        Normal {
            hits: &[("GE_Player_Female051_Melee1_Damage", 224_086)],
            next: Some((250_445, 863_868)),
            any_skill: 850_104,
            jump: 250_451,
        },
        Normal {
            hits: &[
                ("GE_Player_Female051_Melee2_Damage", 166_788),
                ("GE_Player_Female051_Melee3_Damage", 400_303),
                ("GE_Player_Female051_Melee3_Damage", 520_303),
            ],
            next: Some((499_388, 933_780)),
            any_skill: 916_968,
            jump: 348_905,
        },
        Normal {
            hits: &[
                ("GE_Player_Female051_Melee4_Damage", 116_667),
                ("GE_Player_Female051_Melee5_Damage", 382_921),
            ],
            next: Some((499_131, 1_258_254)),
            any_skill: 1_249_156,
            jump: 616_572,
        },
        Normal {
            hits: &[
                ("GE_Player_Female051_Melee6_Damage", 150_194),
                ("GE_Player_Female051_Melee7_Damage", 547_928),
                ("GE_Player_Female051_Melee8_Damage", 616_566),
            ],
            next: Some((630_642, 1_465_455)),
            any_skill: 1_438_189,
            jump: 665_840,
        },
        Normal {
            hits: &[("GE_Player_Female051_Melee9_Damage", 483_970)],
            next: None,
            any_skill: 916_257,
            jump: 613_218,
        },
    ],
    skill: [
        ("GE_Player_Female051_Skill1_Damage", 147_581),
        ("GE_Player_Female051_Skill2_Damage", 265_589),
        ("GE_Player_Female051_Skill3_Damage", 382_343),
        ("GE_Player_Female051_Skill4_Damage", 1_100_000),
    ],
    skill_recovery: 1_635_927,
    skill_jump: 1_601_898,
    extra: [
        "GE_Player_Female051_Skill_Kill_Damage_lv1",
        "GE_Player_Female051_Skill_Kill_Damage_lv2",
    ],
    burst: [
        "GE_Player_Female051_UltraSkill1_Damage",
        "GE_Player_Female051_UltraSkill2_Damage",
        "GE_Player_Female051_UltraSkill3_Damage",
        "GE_Player_Female051_UltraSkill4_Damage",
    ],
    support: SupportEntry {
        ability_id: "GA_Female046_QTE",
        damage_effect_id: "GE_Player_Female051_QTE1_Damage",
        hit_delay_us: 100_000,
        recovery_us: 600_000,
        extra_damage_effects: &["GE_Player_Female051_QTE2_Damage"],
    },
    riposte: "GE_Player_Female051_PerfectEvadeAttack_Damage",
    riposte_impact: 199_513,
    plunge: "GE_Player_Female051_AirAttack_Damage",
    plunge_recovery: 183_741,
    release: super::super::cinematics::Release::Notify {
        progress_us: 4_161_654,
        montage: "char_f_skill_utraskill_Montage",
    },
};
