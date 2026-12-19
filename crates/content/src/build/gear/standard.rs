use super::super::*;
use crate::simulation::GameActorConfig;

// Only the ordered, item-independent flow belongs here. Keep custom item
// contracts, name lookup semantics and static-stat contributions with owners.
macro_rules! ordered_projections {
    ($($name:ident ($label:literal, $selected:ident) {
        parameters: $expected:expr;
        proc: $proc:expr;
        metadata: $metadata:expr;
    })*) => {
        $(pub(in crate::build) fn $name(
            tables: &BTreeMap<String, Value>,
            schema_version: u32,
            content_id: &str,
            actor: &mut GameActorConfig,
            positions: &[usize],
        ) -> Result<Value, String> {
            let native = compile_weapon_values(tables, schema_version, content_id, actor)?;
            let parameters = WeaponParameters::read(&native, $label)?
                .ordered(&$expected)?;
            let $selected = |index: usize| receipt(&parameters[index]["selected"]["value"]);
            let proc = $proc;
            finish_weapon_projection(actor, positions, proc, native, $metadata)
        })*
    };
}

ordered_projections! {
    appliance("Appliance", selected) {
        parameters: [("buff_Appliance_Up", true)];
        proc: GearProcConfig::ApplianceDamage { damage_bonus: ratio(selected(0)?)? };
        metadata: json!({"runtime_execution_validated": false});
    }
    prokaryon("Prokaryon", selected) {
        parameters: [("buff_Prokaryon_Up", true)];
        proc: GearProcConfig::ProkaryonDamage { damage_bonus: ratio(selected(0)?)? };
        metadata: json!({"runtime_execution_validated": false});
    }
    paper_plane("Paper Plane", selected) {
        parameters: [("buff_PaperPlane_Up", true)];
        proc: GearProcConfig::PaperPlaneDamage { damage_bonus: ratio(selected(0)?)? };
        metadata: json!({"runtime_execution_validated": false});
    }
    boxing_candy("Boxing Candy", selected) {
        parameters: [("buff_BoxingCandy_Up", true), ("buff_BoxingCandy_Up2", true)];
        proc: GearProcConfig::BoxingCandyDamage {
            damage_bonus: ratio(selected(0)?)?,
            low_hp_damage_bonus: ratio(selected(1)?)?,
        };
        metadata: json!({"runtime_execution_validated": true});
    }
    demon_blade("Ravenous Blade", selected) {
        parameters: [
            ("buff_DemonBlade_Crit", true),
            ("buff_DemonBlade_CritDamageUp", true),
            ("buff_DemonBlade_CD", false),
        ];
        proc: {
            let duration_us = weapon_seconds_to_us(selected(2)?, "Ravenous Blade duration")?;
            GearProcConfig::DemonBlade {
                crit_rate_bonus: ratio(selected(0)?)?,
                crit_damage_per_stack: ratio(selected(1)?)?,
                duration_us,
                icd_us: 300_000,
            }
        };
        metadata: json!({"runtime_execution_validated": false});
    }
    gold_wool("Gold Wool", selected) {
        parameters: [
            ("buff_GoldWool_Up", true),
            ("buff_GoldWool_CritDamageUp", true),
            ("buff_GoldWool_CD", false),
        ];
        proc: {
            let duration_us = weapon_seconds_to_us(selected(2)?, "Gold Wool duration")?;
            GearProcConfig::GoldWool {
                lakshana_bonus: ratio(selected(0)?)?,
                crit_damage_bonus: ratio(selected(1)?)?,
                duration_us,
            }
        };
        metadata: json!({"runtime_execution_validated": true});
    }
    knight_candy("Knight Candy", selected) {
        parameters: [("buff_KnightCandy_CritDamageUp", true), ("buff_KnightCandy_CD", false)];
        proc: {
            let duration_us = weapon_seconds_to_us(selected(1)?, "Knight Candy duration")?;
            GearProcConfig::KnightCandyCritDamage {
                crit_damage_per_stack: ratio(selected(0)?)?,
                duration_us,
            }
        };
        metadata: json!({"runtime_execution_validated": true});
    }
    lunarphase("Blushing Mirage", selected) {
        parameters: [
            ("buff_LunarPhase_Atk", true),
            ("buff_LunarPhase_Up", true),
            ("buff_LunarPhase_DefIgnore", true),
            ("buff_LunarPhase_CD", false),
        ];
        proc: {
            let duration_us = weapon_seconds_to_us(selected(3)?, "Blushing Mirage duration")?;
            GearProcConfig::LunarPhase {
                atk_bonus: ratio(selected(0)?)?,
                cosmos_bonus: ratio(selected(1)?)?,
                def_ignore: ratio(selected(2)?)?,
                duration_us,
            }
        };
        metadata: json!({"runtime_execution_validated":true,
            "runtime_evidence":"T1-T5 legal Shinku scripts fund two initial Bursts from zero, check native packet damage with independent base-ATK/Cosmos/DEF arithmetic and preserve off-field window expiry, aggregation and replay through native/WASM/Worker consumers.",
            "known_gaps":"The Shinku scenario exercises initial Bursts. Native callback order, clock behavior, listener cleanup and Rage follow-up event dispatch remain unverified."});
    }
    moon("Stellar Veil", selected) {
        parameters: [
            ("buff_moon_PsycheUp", true),
            ("buff_moon_CritDamageUp", true),
            ("buff_moon_CD", false),
        ];
        proc: {
            let duration_us = weapon_seconds_to_us(selected(2)?, "Stellar Veil duration")?;
            GearProcConfig::Moon {
                psyche_bonus: ratio(selected(0)?)?,
                crit_damage_per_stack: ratio(selected(1)?)?,
                duration_us,
                icd_us: 100_000,
            }
        };
        metadata: json!({"runtime_execution_validated": false});
    }
    motor_candy("Motor Candy", selected) {
        parameters: [("buff_MotorCandy_CD", false), ("buff_MotorCandy_AtkUp", true)];
        proc: {
            let duration_us = weapon_seconds_to_us(selected(0)?, "Motor Candy duration")?;
            GearProcConfig::MotorCandyAtk {
                atk_per_stack: ratio(selected(1)?)?,
                interval_us: duration_us,
            }
        };
        metadata: json!({"runtime_execution_validated": true});
    }
    noros("Noros", selected) {
        parameters: [
            ("buff_nonos_AtkUp", true),
            ("buff_nonos_CD", false),
            ("buff_nonos_CD2", false),
        ];
        proc: {
            let micros = |index: usize| integral_micros(
                selected(index)?,
                "Noros requires positive integral microseconds",
                "Noros duration exceeds u64",
            );
            GearProcConfig::NorosAtk {
                atk_bonus: ratio(selected(0)?)?,
                duration_us: micros(1)?,
                cooldown_us: micros(2)?,
            }
        };
        metadata: json!({"runtime_execution_validated": false});
    }
    twinbirds("Twinflight", selected) {
        parameters: [
            ("Buff_TwinBirds_MagUp", false),
            ("Buff_TwinBirds_PsycheUp", true),
            ("buff_TwinBirds_CritUp1", true),
            ("buff_TwinBirds_CritUp3", true),
            ("buff_TwinBirds_CritUp1_CD", false),
        ];
        proc: {
            let duration_us = weapon_seconds_to_us(selected(4)?, "Twinflight duration")?;
            GearProcConfig::Twinbirds {
                cycle_intensity_bonus: ratio(selected(0)?)?,
                psyche_bonus: ratio(selected(1)?)?,
                team_crit_damage_bonus: ratio(selected(2)?)?,
                self_crit_damage_bonus: ratio(selected(3)?)?,
                duration_us,
            }
        };
        metadata: json!({"runtime_execution_validated": true});
    }
}
