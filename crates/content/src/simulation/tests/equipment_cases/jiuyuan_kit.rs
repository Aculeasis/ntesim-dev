use super::*;

#[test]
fn jiuyuan_rose_pact_a1_a5_and_resonance_6() {
    let source = "
        options stop=victory crit=fixed;
        jiuyuan char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=100;
        target hp=100000000 def=1080 resist%=0; active jiuyuan;
        jiuyuan skill; wait_until(2); jiuyuan burst; wait_until(9); jiuyuan attack;";
    // Skill and Burst use Lv1 before resonance and Lv2 after it. The Pact
    // adds 50 ATK at A1, ×1.08 at A5, and ×12/11 through RES at A6.
    for (awakening, skill, burst, normal) in [
        (0, "180/1", "309/1", "109/1"),
        (1, "189/1", "6489/20", "109/1"),
        (5, "220563/1000", "378189/1000", "235/2"),
        (6, "661689/2750", "1134567/2750", "235/2"),
    ] {
        let source = source.replace("awakening=0", &format!("awakening={awakening}"));
        let mut req = super::super::support::live_source_request(&source);
        let actor = &mut req.actors[0];
        actor.static_stats.base_atk = 1000;
        actor.static_stats.atk = Ratio {
            numerator: 1000,
            denominator: 1,
        };
        actor.static_stats.damage_bonus = Ratio::zero();
        actor.static_stats.elemental_bonus = Ratio::zero();
        actor.static_stats.elemental_bonuses.clear();
        let report = super::super::support::run_completed(&req);
        let hits = report["hit_receipts"].as_array().unwrap();
        for (effect, expected) in [
            ("GE_Player_Kuhara_Skill1_Damage", skill),
            ("GE_Player_Kuhara_UltraSkill1_Damage", burst),
            ("GE_Player_Kuhara_Melee1_Damage", normal),
        ] {
            let hit = hits
                .iter()
                .find(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == effect)
                .unwrap();
            assert_eq!(
                hit["non_crit_damage"], expected,
                "awakening={awakening} {effect}"
            );
        }
        assert_eq!(report["final_actor_states"][0]["spent_energy"], 100);
        assert!(
            super::super::support::final_buffs(&report)
                .iter()
                .all(|buff| buff["id"] != "jiuyuan.rose_pact")
        );
    }
}
