use super::super::*;
use crate::simulation::GameActorConfig;

// Keep validation order and lookup semantics explicit. Custom item contracts
// and static-stat contributions stay with their owners.
macro_rules! ordered_projections {
    ($($name:ident ($label:literal, $selected:ident) {
        $(wearer: $wearer:literal;)?
        parameters: $expected:expr;
        proc: $proc:expr;
        metadata: $metadata:expr;
    })*) => {
        $(pub(crate) fn $name(
            tables: &BTreeMap<String, Value>,
            schema_version: u32,
            content_id: &str,
            actor: &mut GameActorConfig,
            positions: &[usize],
        ) -> Result<Value, String> {
            $(weapon_wearer_item(tables, &actor.character_id, $wearer, $label)?;)?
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
    lone_pawn("e8=Q#", selected) {
        wearer: "fork_nitsa";
        parameters: ntesim_data::weapon_refinements::LONE_PAWN_PARAMETERS;
        proc: GearProcConfig::LonePawn {
            crit_rate_bonus: ratio(selected(0)?)?,
            mental_bonus: ratio(selected(1)?)?,
            psyche_bonus: ratio(selected(2)?)?,
            crit_damage_bonus: ratio(selected(3)?)?,
            duration_us: 25_000_000,
        };
        metadata: json!({"runtime_execution_validated": true});
    }
    dotted_horizon("Dotted Horizon", selected) {
        wearer: "fork_exe";
        parameters: ntesim_data::weapon_refinements::DOTTED_HORIZON_PARAMETERS;
        proc: GearProcConfig::DottedHorizon {
            crit_damage_bonus: ratio(selected(0)?)?,
            atk_bonus: ratio(selected(1)?)?,
            summon_damage_per_stack: ratio(selected(2)?)?,
            duration_us: weapon_seconds_to_us(selected(3)?, "Dotted Horizon duration")?,
        };
        metadata: json!({"runtime_execution_validated": true});
    }
    echoes_on_hold("Echoes on Hold", selected) {
        wearer: "fork_elyms";
        parameters: ntesim_data::weapon_refinements::ECHOES_ON_HOLD_PARAMETERS;
        proc: GearProcConfig::EchoesOnHold {
            atk_bonus: ratio(selected(0)?)?,
            team_def_ignore: ratio(selected(1)?)?,
            wearer_def_ignore: ratio(selected(2)?)?,
            def_ignore_duration_us: weapon_seconds_to_us(
                selected(3)?, "Echoes on Hold DEF Ignore duration",
            )?,
            cosmos_penetration: ratio(selected(4)?)?,
            cosmos_penetration_duration_us: weapon_seconds_to_us(
                selected(5)?, "Echoes on Hold Cosmos penetration duration",
            )?,
        };
        metadata: json!({
            "runtime_execution_validated": true,
            "known_gaps": "Native event ordering, packet counting and replacement between competing copies have not been confirmed in live combat."
        });
    }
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

// Item lookup happens before native compilation; description lookup happens
// after proc construction. Members-only validation deliberately diagnoses
// missing names later, whereas unique validation rejects duplicates up front.
macro_rules! named_projections {
    ($($name:ident ($label:literal, $tables:ident, $actor:ident, $native:ident, $parameter:ident) {
        item: $item:ident = $lookup:expr;
        parameters: $validation:ident $expected:expr;
        proc: $proc:expr;
        metadata: $metadata:expr;
    })*) => {
        $(pub(crate) fn $name(
            $tables: &BTreeMap<String, Value>,
            schema_version: u32,
            content_id: &str,
            $actor: &mut GameActorConfig,
            positions: &[usize],
        ) -> Result<Value, String> {
            let $item = $lookup;
            let $native = compile_weapon_values($tables, schema_version, content_id, $actor)?;
            let parameters = named_projections!(@parameters $validation, &$native, &$expected, $label);
            let $parameter = |name: &str| parameters.fraction(name);
            let proc = $proc;
            let metadata = $metadata;
            finish_weapon_projection($actor, positions, proc, $native, metadata)
        })*
    };
    (@parameters members, $native:expr, $expected:expr, $label:expr) => {{
        let parameters = WeaponParameters::read($native, $label)?;
        parameters.check_members($expected)?;
        parameters
    }};
    (@parameters unique, $native:expr, $expected:expr, $label:expr) => {
        WeaponParameters::new($native, $expected, $label)?
    };
}

named_projections! {
    bopu("Cosmos Daze, Wild Reverie", tables, actor, native, parameter) {
        item: item = {
            let item = equipped_item(tables, actor, "fork_bopu", "Cosmos Daze, Wild Reverie")?;
            require_nonexclusive(item, "Cosmos Daze, Wild Reverie")?;
            item
        };
        parameters: members [
            ("buff_haokewu_CD", false),
            ("buff_haokewu_Up", true),
            ("buff_haokewu_CD2", false),
        ];
        proc: {
            let duration_us = weapon_seconds_to_us(
                parameter("buff_haokewu_CD")?, "Cosmos Daze, Wild Reverie duration",
            )?;
            let cooldown_us = weapon_seconds_to_us(
                parameter("buff_haokewu_CD2")?, "Cosmos Daze, Wild Reverie cooldown",
            )?;
            GearProcConfig::BopuDamage {
                damage_bonus: ratio(parameter("buff_haokewu_Up")?)?,
                duration_us,
                cooldown_us,
            }
        };
        metadata: {
            let description = upgrade_description(tables, item, actor.weapon_tier, "Cosmos Daze, Wild Reverie")?;
            json!({"runtime_execution_validated": true,
                "native_description": native_description(&description["Description"])})
        };
    }
    butterfly("Reality Refuge", tables, actor, native, parameter) {
        item: _item = {
            let item = equipped_item(tables, actor, "fork_Butterfly", "Reality Refuge")?;
            require_nonexclusive(item, "Reality Refuge")?;
            item
        };
        parameters: members [
            ("buff_Butterfly_DamageUpNatureBase", true),
            ("buff_Butterfly_attachedup", true),
            ("buff_Butterfly_attachedup2", true),
            ("buff_Butterfly_CD", false),
        ];
        proc: {
            let duration_us = weapon_seconds_to_us(parameter("buff_Butterfly_CD")?, "Reality Refuge duration")?;
            GearProcConfig::ButterflyDamage {
                anima_bonus: ratio(parameter("buff_Butterfly_DamageUpNatureBase")?)?,
                attachment_bonus: ratio(parameter("buff_Butterfly_attachedup")?)?,
                ult_attachment_bonus: ratio(parameter("buff_Butterfly_attachedup2")?)?,
                ult_duration_us: duration_us,
            }
        };
        metadata: json!({"runtime_execution_validated": true});
    }
    crowbar("Time Bandit", tables, actor, native, parameter) {
        item: item = equipped_item(tables, actor, "fork_Crowbar", "Time Bandit")?;
        parameters: members [("buff_Crowbar_Unbal", false), ("buff_Crowbar_CD", false)];
        proc: GearProcConfig::CrowbarBreak {
            break_intensity_bonus: ratio(parameter("buff_Crowbar_Unbal")?)?,
            duration_us: weapon_seconds_to_us(parameter("buff_Crowbar_CD")?, "Time Bandit duration")?,
        };
        metadata: {
            let description = upgrade_description(tables, item, actor.weapon_tier, "Time Bandit")?;
            json!({"runtime_execution_validated": true,
                "native_description": native_description(&description["Description"])})
        };
    }
    far_side_moon("Far Side of the Moon", tables, actor, native, parameter) {
        item: _item = equipped_item(tables, actor, "fork_prism", "Far Side of the Moon")?;
        parameters: members [
            ("buff_Prism_CritUp", true),
            ("buff_Prism_DamageUp1", true),
            ("buff_Prism_DamageUp2", true),
            ("buff_Prism_LakshanaUp", true),
            ("buff_Prism_DamageUp2_CD", false),
        ];
        proc: {
            let duration_us = weapon_seconds_to_us(
                parameter("buff_Prism_DamageUp2_CD")?, "Far Side of the Moon duration",
            )?;
            GearProcConfig::FarSideMoon {
                crit_rate_bonus: ratio(parameter("buff_Prism_CritUp")?)?,
                skill_damage_bonus: ratio(parameter("buff_Prism_DamageUp1")?)?,
                basic_attack_damage_bonus: ratio(parameter("buff_Prism_DamageUp2")?)?,
                lakshana_damage_bonus: ratio(parameter("buff_Prism_LakshanaUp")?)?,
                duration_us,
            }
        };
        metadata: json!({"runtime_execution_validated":true,
            "runtime_evidence":"The wearer receives the full Skill bonus from the first hit. Redirect admission refreshes the Basic Attack and Lakshana bonuses for 15 World seconds.",
            "known_gaps":"Damage categories approximate native damage tags when packet tags are unavailable."});
    }
    kite("Watch Your Heads!", tables, actor, native, parameter) {
        item: item = equipped_item(tables, actor, "fork_Kite", "Watch Your Heads!")?;
        parameters: members [
            ("buff_Kite_AtkUp", true),
            ("buff_Kite_CD", false),
            ("buff_Kite_Up", true),
        ];
        proc: {
            let duration_us = weapon_seconds_to_us(parameter("buff_Kite_CD")?, "Watch Your Heads! duration")?;
            GearProcConfig::KiteAtk {
                atk_bonus: ratio(parameter("buff_Kite_AtkUp")?)?,
                lakshana_bonus: ratio(parameter("buff_Kite_Up")?)?,
                duration_us,
            }
        };
        metadata: {
            let description = upgrade_description(tables, item, actor.weapon_tier, "Watch Your Heads!")?;
            json!({"runtime_execution_validated": true,
                "native_description": native_description(&description["Description"])})
        };
    }
    oraora("Oraora!", tables, actor, native, parameter) {
        item: item = {
            let item = equipped_item(tables, actor, "fork_oulaquantao", "Oraora!")?;
            require_nonexclusive(item, "Oraora!")?;
            item
        };
        parameters: members [("buff_wujinjieti_CD", false), ("buff_wujinjieti_Up", true)];
        proc: {
            let duration_us = weapon_seconds_to_us(parameter("buff_wujinjieti_CD")?, "Oraora! duration")?;
            GearProcConfig::OraoraBasicAttackDamage {
                damage_bonus_per_stack: ratio(parameter("buff_wujinjieti_Up")?)?,
                duration_us,
            }
        };
        metadata: {
            let description = upgrade_description(tables, item, actor.weapon_tier, "Oraora!")?;
            json!({"runtime_execution_validated": true,
                "native_description": native_description(&description["Description"])})
        };
    }
    whale("Song of the Whale", tables, actor, native, parameter) {
        item: item = {
            let item = equipped_item(tables, actor, "fork_Whale", "Song of the Whale")?;
            require_nonexclusive(item, "Song of the Whale")?;
            item
        };
        parameters: members [
            ("buff_Whale_AtkUp", true),
            ("buff_Whale_Up", true),
            ("buff_Whale_Hp", true),
            ("buff_Whale_CD", false),
        ];
        proc: GearProcConfig::WhaleAtk {
            atk_bonus: ratio(parameter("buff_Whale_AtkUp")?)?,
            broken_damage_bonus: ratio(parameter("buff_Whale_Up")?)?,
            kill_heal: ratio(parameter("buff_Whale_Hp")?)?,
            kill_heal_cooldown_us: weapon_seconds_to_us(
                parameter("buff_Whale_CD")?, "Song of the Whale kill-heal cooldown",
            )?,
        };
        metadata: {
            let description = upgrade_description(tables, item, actor.weapon_tier, "Song of the Whale")?;
            json!({"runtime_execution_validated": true,
                "native_description": native_description(&description["Description"])})
        };
    }
    black_book("Black Tome", tables, actor, native, parameter) {
        item: _item = weapon_wearer_item(tables, &actor.character_id, "fork_BlackBook", "Black Tome")?;
        parameters: unique crate::weapons::black_book::PARAMETERS;
        proc: GearProcConfig::BlackBookBreak {
            break_intensity_bonus: ratio(parameter("buff_BlackBook2_Unbal")?)?,
        };
        metadata: json!({"runtime_execution_validated": true,
            "native_description": native_description(&native["description"])});
    }
    dustbin("Decomposer", tables, actor, native, parameter) {
        item: _item = weapon_wearer_item(tables, &actor.character_id, "fork_dustbin", "Decomposer")?;
        parameters: unique [
            ("buff_dustbin_Unbal", false),
            ("buff_dustbin_CD", false),
            ("buff_dustbin_CD2", false),
        ];
        proc: GearProcConfig::DustbinBreak {
            break_intensity_bonus: ratio(parameter("buff_dustbin_Unbal")?)?,
            duration_us: weapon_seconds_to_us(parameter("buff_dustbin_CD")?, "Decomposer duration")?,
            cooldown_us: weapon_seconds_to_us(parameter("buff_dustbin_CD2")?, "Decomposer trigger cooldown")?,
        };
        metadata: json!({"runtime_execution_validated": false,
            "native_description": native_description(&native["description"])});
    }
    jiaojuan("Film - MANISH", tables, actor, native, parameter) {
        item: _item = weapon_wearer_item(tables, &actor.character_id, "fork_jiaojuan", "Film - MANISH")?;
        parameters: unique [
            ("buff_oulaquantao_Unbal", false),
            ("buff_oulaquantao_Up", true),
        ];
        proc: GearProcConfig::JiaojuanBreak {
            break_intensity_bonus: ratio(parameter("buff_oulaquantao_Unbal")?)?,
            broken_damage_bonus: ratio(parameter("buff_oulaquantao_Up")?)?,
        };
        metadata: json!({"runtime_execution_validated": true,
            "native_description": native_description(&native["description"])});
    }
    jingmotingyuan("Silent Garden", tables, actor, native, parameter) {
        item: _item = weapon_wearer_item(tables, &actor.character_id, "fork_jingmotingyuan", "Silent Garden")?;
        parameters: unique crate::weapons::jingmotingyuan::PARAMETERS;
        proc: GearProcConfig::JingmotingyuanCrit {
            crit_damage_bonus: ratio(parameter("buff_tingyuan_CritDamageUp")?)?,
            duration_us: weapon_seconds_to_us(parameter("buff_tingyuan_CD")?, "Silent Garden duration")?,
        };
        metadata: json!({"runtime_execution_validated": true,
            "native_description": native_description(&native["description"])});
    }
    police_rat("Justice Executioner", tables, actor, native, parameter) {
        item: _item = {
            let item = weapon_wearer_item(tables, &actor.character_id, "fork_PoliceRat", "Justice Executioner")?;
            require_nonexclusive(item, "Justice Executioner")?;
            item
        };
        parameters: unique crate::weapons::police_rat::PARAMETERS;
        proc: GearProcConfig::PoliceRatBoss {
            atk_bonus: ratio(parameter("buff_PoliceRat_AtkUp")?)?,
            boss_damage_bonus: ratio(parameter("buff_PoliceRat_Up")?)?,
        };
        metadata: json!({"runtime_execution_validated": true,
            "native_description": native_description(&native["description"]),
            "summon_arc_scope": "buff_PoliceRat_SkillDamage and buff_Rat_CD drive the Arc: Officer Whisker summon; executed via Arc admission and periodic ticks"});
    }
    snowman("Solifugae Vita", tables, actor, native, parameter) {
        item: _item = weapon_wearer_item(tables, &actor.character_id, "fork_snowman", "Solifugae Vita")?;
        parameters: unique [("buff_snowman_AtkUp", true)];
        proc: GearProcConfig::SnowmanShieldAtk {
            atk_bonus: ratio(parameter("buff_snowman_AtkUp")?)?,
        };
        metadata: json!({"runtime_execution_validated": true,
            "native_description": native_description(&native["description"])});
    }
    thief_candy("Thief's Candy", tables, actor, native, parameter) {
        item: _item = weapon_wearer_item(tables, &actor.character_id, "fork_ThiefCandy", "Thief's Candy")?;
        parameters: unique [("buff_ThiefCandy_Up", true), ("buff_ThiefCandy_CD", false)];
        proc: GearProcConfig::ThiefCandyDodge {
            damage_bonus: ratio(parameter("buff_ThiefCandy_Up")?)?,
            duration_us: weapon_seconds_to_us(parameter("buff_ThiefCandy_CD")?, "Thief's Candy duration")?,
        };
        metadata: json!({"runtime_execution_validated": true,
            "native_description": native_description(&native["description"])});
    }
    tiger_tally("Commander Tiger Talisman", tables, actor, native, parameter) {
        item: _item = weapon_wearer_item(tables, &actor.character_id, "fork_TigerTally", "Commander Tiger Talisman")?;
        parameters: unique [
            ("buff_TigerTally_AtkUp", true),
            ("buff_TigerTally_NormalUp", true),
            ("buff_TigerTally_CD", false),
            ("buff_TigerTally_CD4", false),
            ("buff_TigerTally_Qup", true),
            ("buff_TigerTally_CD3", false),
        ];
        proc: {
            let duration_us = weapon_seconds_to_us(parameter("buff_TigerTally_CD")?, "Commander Tiger Talisman duration")?;
            let talisman_window_us = weapon_seconds_to_us(parameter("buff_TigerTally_CD4")?, "Commander Tiger Talisman talisman window")?;
            let boss_damage_duration_us = weapon_seconds_to_us(parameter("buff_TigerTally_CD3")?, "Arc Commander Tiger Talisman duration")?;
            GearProcConfig::TigerTallyAtk {
                atk_bonus: ratio(parameter("buff_TigerTally_AtkUp")?)?,
                normal_damage_bonus: ratio(parameter("buff_TigerTally_NormalUp")?)?,
                duration_us,
                talisman_window_us,
                boss_damage_bonus: ratio(parameter("buff_TigerTally_Qup")?)?,
                boss_damage_duration_us,
            }
        };
        metadata: json!({"runtime_execution_validated": true,
            "excluded_native_clauses": [],
            "native_description": native_description(&native["description"])});
    }
    tuansanlang("Danzaburou", tables, actor, native, parameter) {
        item: _item = weapon_wearer_item(tables, &actor.character_id, "fork_tuansanlang", "Danzaburou")?;
        parameters: unique [("buff_tuansanlang_Unbal", false)];
        proc: GearProcConfig::TuansanlangTeam {
            break_intensity_bonus: ratio(parameter("buff_tuansanlang_Unbal")?)?,
        };
        metadata: json!({"runtime_execution_validated": true,
            "native_description": native_description(&native["description"])});
    }
    worldrain("Worldrain", tables, actor, native, parameter) {
        item: _item = weapon_wearer_item(tables, &actor.character_id, "fork_Worldrain", "Worldrain")?;
        parameters: unique [
            ("buff_worldrain_CosmosUp", true),
            ("buff_worldrain_Mag", false),
            ("buff_worldrain_CD", false),
        ];
        proc: GearProcConfig::WorldrainDamage {
            damage_bonus: ratio(parameter("buff_worldrain_CosmosUp")?)?,
            cycle_intensity_bonus: ratio(parameter("buff_worldrain_Mag")?)?,
            duration_us: weapon_seconds_to_us(parameter("buff_worldrain_CD")?, "Worldrain CI duration")?,
        };
        metadata: json!({"runtime_execution_validated": true});
    }
    yaodao("Crimson Hexblade", tables, actor, native, parameter) {
        item: _item = {
            let item = weapon_wearer_item(tables, &actor.character_id, "fork_yaodao", "Crimson Hexblade")?;
            require_nonexclusive(item, "Crimson Hexblade")?;
            item
        };
        parameters: unique [("GE_Fork_yaodao_Skill_Damage", true)];
        proc: GearProcConfig::YaodaoParry {
            parry_damage_ratio: ratio(parameter("GE_Fork_yaodao_Skill_Damage")?)?,
        };
        metadata: json!({"runtime_execution_validated": false,
            "native_description": native_description(&native["description"])});
    }
    yuren("Rainman", tables, actor, native, parameter) {
        item: _item = {
            let item = weapon_wearer_item(tables, &actor.character_id, "fork_yuren", "Rainman")?;
            require_nonexclusive(item, "Rainman")?;
            item
        };
        parameters: unique crate::weapons::yuren::PARAMETERS;
        proc: GearProcConfig::YurenHp {
            hp_bonus: ratio(parameter("buff_bowenchanggui_HP")?)?,
            shield_bonus: ratio(parameter("buff_bowenchanggui_shield")?)?,
        };
        metadata: json!({"runtime_execution_validated": true,
            "native_description": native_description(&native["description"])});
    }
}
