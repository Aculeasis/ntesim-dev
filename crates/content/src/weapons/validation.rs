// Pass owner declarations to the shared validator without coupling its
// dispatcher to weapon identities. Bespoke validators remain with their kits.
macro_rules! with_weapon_validators {
    ($define:ident, { $($custom:tt)* }) => {
        $define! {
    weapons {
        ApplianceDamage { damage_bonus } => {
            "weapon:fork_Appliance", "Appliance", "appliance";
            [damage_bonus]; 0;
        }
        BeHappy { heal_ratio, cooldown_us } => {
            "weapon:fork_vine", "Be Happy", "be_happy";
            [heal_ratio]; *cooldown_us;
            *cooldown_us == 0 => "Be Happy requires a positive cooldown";
        }
        BitGame { off_field_atk_base, off_field_atk_per_stack, off_field_icd_us,
                  on_field_psyche_base, on_field_psyche_per_stack } => {
            "weapon:fork_BitGame", "Blow up the Crowd", "bit_game";
            [off_field_atk_base, off_field_atk_per_stack,
             on_field_psyche_base, on_field_psyche_per_stack]; 0;
            *off_field_icd_us == 0 => "Blow up the Crowd requires a positive off-field ICD";
        }
        BitterCake { def_bonus, duration_us, cooldown_us } => {
            "weapon:fork_BitterCake", "The Good, The Bad, The Bitter", "bittercake";
            [def_bonus]; (*duration_us).max(*cooldown_us);
            *duration_us == 0 || *cooldown_us == 0 =>
                "The Good, The Bad, The Bitter requires positive duration and cooldown";
        }
        BlackBookBreak { break_intensity_bonus } => {
            "weapon:fork_BlackBook", "Black Tome", "black_book";
            [break_intensity_bonus]; 0;
        }
        BlastCandyAtk { atk_bonus, duration_us } => {
            "weapon:fork_BlastCandy", "Blast Candy", "blast_candy";
            [atk_bonus]; *duration_us;
            *duration_us == 0 => "Blast Candy requires a positive duration";
        }
        BopuDamage { damage_bonus, duration_us, cooldown_us } => {
            "weapon:fork_bopu", "Cosmos Daze, Wild Reverie", "bopu_damage";
            [damage_bonus]; (*duration_us).max(*cooldown_us);
            *duration_us == 0 || *cooldown_us == 0 =>
                "Cosmos Daze, Wild Reverie requires positive duration and cooldown";
        }
        ButterflyDamage { anima_bonus, attachment_bonus, ult_attachment_bonus, ult_duration_us } => {
            "weapon:fork_Butterfly", "Reality Refuge", "butterfly";
            [anima_bonus, attachment_bonus, ult_attachment_bonus]; *ult_duration_us;
            *ult_duration_us == 0 => "Reality Refuge requires positive duration";
        }
        CastleHealingBonus { healing_bonus, duration_us } => {
            "weapon:fork_Castle", "Call of the Twisted City", "castle_healing_bonus";
            [healing_bonus]; *duration_us;
            *duration_us == 0 => "Call of the Twisted City requires a positive duration";
        }
        CrowbarBreak { break_intensity_bonus, duration_us } => {
            "weapon:fork_Crowbar", "Time Bandit", "crowbar";
            [break_intensity_bonus]; *duration_us;
            *duration_us == 0 => "Time Bandit requires a positive duration";
        }
        DemonBlade { crit_rate_bonus, crit_damage_per_stack, duration_us, icd_us } => {
            "weapon:fork_DemonBlade", "Ravenous Blade", "demon_blade";
            [crit_rate_bonus, crit_damage_per_stack]; *duration_us;
            *duration_us == 0 => "Ravenous Blade requires positive duration";
            *icd_us == 0 => "Ravenous Blade requires positive cooldown";
        }
        DustbinBreak { break_intensity_bonus, duration_us, cooldown_us } => {
            "weapon:fork_dustbin", "Decomposer", "dustbin";
            [break_intensity_bonus]; (*duration_us).max(*cooldown_us);
            *duration_us == 0 => "Decomposer requires a positive duration";
            *cooldown_us == 0 => "Decomposer requires a positive trigger cooldown";
        }
        EternalWaltz { max_hp_bonus, mental_bonus, duration_us } => {
            "weapon:fork_Arachne", "Eternal Waltz", "eternal_waltz";
            [max_hp_bonus, mental_bonus]; *duration_us;
            *duration_us == 0 => "Eternal Waltz requires positive duration";
        }
        FarSideMoon { crit_rate_bonus, skill_damage_bonus, basic_attack_damage_bonus,
                      lakshana_damage_bonus, duration_us } => {
            "weapon:fork_prism", "Far Side of the Moon", "far_side_moon";
            [crit_rate_bonus, skill_damage_bonus, basic_attack_damage_bonus, lakshana_damage_bonus];
            *duration_us;
            *duration_us == 0 => "Far Side of the Moon requires a positive duration";
        }
        ForgottenHpStats { atk_bonus, def_bonus } => {
            "weapon:fork_wuhuakuang", "The Forgotten", "forgotten";
            [atk_bonus, def_bonus]; 0;
        }
        GoldRecord { atk_bonus, qte_crit_damage_bonus, ult_crit_damage_per_stack, duration_us } => {
            "weapon:fork_GoldRecord", "Voice of the Voyager", "gold_record";
            [atk_bonus, qte_crit_damage_bonus, ult_crit_damage_per_stack]; *duration_us;
            *duration_us == 0 => "Voice of the Voyager requires a positive duration";
        }
        GoldWool { lakshana_bonus, crit_damage_bonus, duration_us } => {
            "weapon:fork_GoldWool", "Gold Wool", "gold_wool";
            [lakshana_bonus, crit_damage_bonus]; *duration_us;
            *duration_us == 0 => "Gold Wool requires positive duration";
        }
        JiaojuanBreak { break_intensity_bonus, broken_damage_bonus } => {
            "weapon:fork_jiaojuan", "Film - MANISH", "jiaojuan";
            [break_intensity_bonus, broken_damage_bonus]; 0;
        }
        JingmotingyuanCrit { crit_damage_bonus, duration_us } => {
            "weapon:fork_jingmotingyuan", "Silent Garden", "jingmotingyuan";
            [crit_damage_bonus]; *duration_us;
            *duration_us == 0 => "Silent Garden requires a positive duration";
        }
        KiteAtk { atk_bonus, lakshana_bonus, duration_us } => {
            "weapon:fork_Kite", "Kite", "kite";
            [atk_bonus, lakshana_bonus]; *duration_us;
            *duration_us == 0 => "Watch Your Heads! requires a positive duration";
        }
        KnightCandyCritDamage { crit_damage_per_stack, duration_us } => {
            "weapon:fork_KnightCandy", "Knight Candy", "knight_candy";
            [crit_damage_per_stack]; *duration_us;
            *duration_us == 0 => "Knight Candy requires a positive duration";
        }
        KoinoboriStats { atk_bonus, def_bonus, hp_bonus } => {
            "weapon:fork_koinobori", "A Time Will Come", "koinobori";
            [atk_bonus, def_bonus, hp_bonus]; 0;
        }
        LunarPhase { atk_bonus, cosmos_bonus, def_ignore, duration_us } => {
            "weapon:fork_lunarphase", "Blushing Mirage", "lunarphase";
            [atk_bonus, cosmos_bonus, def_ignore]; *duration_us;
            *duration_us == 0 => "Blushing Mirage requires positive duration";
        }
        MarchingBeyondTime { atk_bonus, state_crit_damage_bonus, crit_damage_per_stack,
                             def_ignore, def_ignore_duration_us } => {
            "weapon:fork_Time", "Marching Beyond Time", "marching_beyond_time";
            [atk_bonus, state_crit_damage_bonus, crit_damage_per_stack, def_ignore];
            *def_ignore_duration_us;
            *def_ignore_duration_us == 0 => "Marching Beyond Time requires a positive DEF ignore duration";
        }
        LonePawn { crit_rate_bonus, mental_bonus, psyche_bonus, crit_damage_bonus, duration_us } => {
            "weapon:fork_nitsa", "e8=Q#", "lone_pawn";
            [crit_rate_bonus, mental_bonus, psyche_bonus, crit_damage_bonus]; *duration_us;
            *duration_us == 0 => "e8=Q# requires a positive duration";
        }
        Moon { psyche_bonus, crit_damage_per_stack, duration_us, icd_us } => {
            "weapon:fork_moon", "Stellar Veil", "moon";
            [psyche_bonus, crit_damage_per_stack]; *duration_us;
            *duration_us == 0 => "Stellar Veil requires positive duration";
            *icd_us == 0 => "Stellar Veil requires positive cooldown";
        }
        MotorCandyAtk { atk_per_stack, interval_us } => {
            "weapon:fork_MotorCandy", "Motor Candy", "motor_candy";
            [atk_per_stack]; 0;
            *interval_us == 0 => "Motor Candy requires a positive interval";
        }
        NorosAtk { atk_bonus, duration_us, cooldown_us } => {
            "weapon:fork_nonos", "Noros", "noros_atk";
            [atk_bonus]; (*duration_us).max(*cooldown_us);
            *duration_us == 0 || *cooldown_us == 0 => "Noros requires positive duration and cooldown";
        }
        OraoraBasicAttackDamage { damage_bonus_per_stack, duration_us } => {
            "weapon:fork_oulaquantao", "Oraora!", "oraora";
            [damage_bonus_per_stack]; *duration_us;
            *duration_us == 0 => "Oraora! requires a positive duration";
        }
        PaperPlaneDamage { damage_bonus } => {
            "weapon:fork_PaperPlane", "Paper Plane", "paper_plane";
            [damage_bonus]; 0;
        }
        PoliceRatBoss { atk_bonus, boss_damage_bonus } => {
            "weapon:fork_PoliceRat", "Justice Executioner", "police_rat_boss";
            [atk_bonus, boss_damage_bonus]; 0;
        }
        ProkaryonDamage { damage_bonus } => {
            "weapon:fork_Prokaryon", "Prokaryon", "prokaryon";
            [damage_bonus]; 0;
        }
        RagingFlames { lakshana_bonus, redirect_ultimate_bonus, redirect_skill_stack_bonus, duration_us } => {
            "weapon:fork_wushoutieyu", "Raging Flames", "raging_flames";
            [lakshana_bonus, redirect_ultimate_bonus, redirect_skill_stack_bonus]; *duration_us;
            *duration_us == 0 => "Raging Flames requires a positive duration";
        }
        RoseThorn { atk_bonus, crit_damage_per_stack, duration_us, broken_extension_us } => {
            "weapon:fork_Rose", "Bohemian Rose", "rose_thorn";
            [atk_bonus, crit_damage_per_stack];
            (*duration_us).max(*broken_extension_us).max(crate::weapons::rose::ICD_US);
            *duration_us == 0 => "Bohemian Rose requires a positive thorn duration";
            *broken_extension_us == 0 => "Bohemian Rose requires a positive Broken extension";
        }
        SnowmanShieldAtk { atk_bonus } => {
            "weapon:fork_snowman", "Solifugae Vita", "snowman";
            [atk_bonus]; 0;
        }
        SpiderTeamAtk { atk_bonus_per_stack, atk_bonus_max_stack, duration_us } => {
            "weapon:fork_spider", "Failing You, Heavy in My Heart", "spider";
            [atk_bonus_per_stack, atk_bonus_max_stack]; *duration_us;
            *duration_us == 0 => "Failing You, Heavy in My Heart requires a positive duration";
        }
        ThiefCandyDodge { damage_bonus, duration_us } => {
            "weapon:fork_ThiefCandy", "Thief's Candy", "thief_candy";
            [damage_bonus]; *duration_us;
            *duration_us == 0 => "Thief's Candy requires a positive duration";
        }
        TigerTallyAtk { atk_bonus, normal_damage_bonus, duration_us, talisman_window_us,
                        boss_damage_bonus, boss_damage_duration_us } => {
            "weapon:fork_TigerTally", "TigerTally", "tiger_tally";
            [atk_bonus, normal_damage_bonus, boss_damage_bonus]; *duration_us;
            [*duration_us, *talisman_window_us, *boss_damage_duration_us].contains(&0) =>
                "Commander Tiger Talisman requires positive durations";
        }
        Twinbirds { cycle_intensity_bonus, psyche_bonus, team_crit_damage_bonus,
                    self_crit_damage_bonus, duration_us } => {
            "weapon:fork_twinbirds", "Twinflight", "twinbirds";
            [psyche_bonus, cycle_intensity_bonus, team_crit_damage_bonus, self_crit_damage_bonus];
            *duration_us;
            *duration_us == 0 => "Twinflight requires positive duration";
        }
        WhaleAtk { atk_bonus, broken_damage_bonus, kill_heal, kill_heal_cooldown_us } => {
            "weapon:fork_Whale", "Song of the Whale", "whale_atk";
            [atk_bonus, broken_damage_bonus, kill_heal]; 0;
            *kill_heal_cooldown_us == 0 => "Song of the Whale requires a positive kill-heal cooldown";
        }
        WorldrainDamage { damage_bonus, cycle_intensity_bonus, duration_us } => {
            "weapon:fork_Worldrain", "Worldrain", "worldrain";
            [damage_bonus, cycle_intensity_bonus]; *duration_us;
            *duration_us == 0 => "Worldrain requires positive CI duration";
        }
        WrongGate { atk_bonus, anima_damage_bonus, ally_damage_bonus, duration_us } => {
            "weapon:fork_Door", "The Wrong Gate", "the_wrong_gate";
            [atk_bonus, anima_damage_bonus, ally_damage_bonus]; *duration_us;
            *duration_us == 0 => "The Wrong Gate requires a positive duration";
        }
        YurenHp { hp_bonus, shield_bonus } => {
            "weapon:fork_yuren", "Rainman", "yuren_hp";
            [hp_bonus, shield_bonus]; 0;
        }
    }
            custom { $($custom)* }
        }
    };
}

pub(crate) use with_weapon_validators;
