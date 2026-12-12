use super::*;

#[test]
fn shared_energy_and_rng_continuing_rotation_preserves_streams_and_conservation() {
    let source = "
        options duration=20 crit=fixed;
        mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=50 start_cycle=100;
        mint add stats ce%=0.12;
        sakiri char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=118;
        zero char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_energy=0;
        target hp=100000000 def=1080 resist%=0; active mint;
        mint skill; sakiri swap; sakiri burst; zero swap; zero skill;
        wait_until(12); mint swap; mint skill;";
    let mut request = super::support::live_source_request(source);
    request.stochastic_crit = Some(ResearchCritPolicy {
        roll_policy: ResearchCritRollPolicy::IndependentPerTargetHitV1,
        eligible_effects: BTreeMap::from([
            (
                "character:1019".into(),
                BTreeSet::from(["GE_Player_Mint_Skill1_Damage_New".into()]),
            ),
            ("character:1003".into(), BTreeSet::from(["*".into()])),
        ]),
        actor_sequences: BTreeMap::from([
            ("character:1019".into(), 54),
            ("character:1003".into(), 55),
        ]),
    });

    let report = super::support::run_completed(&request);
    let states = report["final_actor_states"].as_array().unwrap();
    assert!(states.iter().all(|actor| actor["energy_conserved"] == true));
    assert!(states[0]["energy"].as_u64().unwrap() > 50);
    assert_eq!(states[1]["spent_energy"], 120);
    assert!(states[1]["overflow_energy"].as_u64().unwrap() > 0);
    assert!(report["trace"].as_array().unwrap().iter().any(|entry| {
        entry["active_actor"] == 2
            && entry["energy_fanout"]["source"] == "zero_hit"
            && entry["energy_fanout"]["recipients"][0]["recipient_actor_index"] == 0
            && entry["energy_fanout"]["recipients"][0]["distribution"] == "3/5"
    }));

    let streams = &report["rng"]["streams"];
    assert_eq!(streams["character:1019"]["draws"], 4);
    assert!(streams["character:1003"]["draws"].as_u64().unwrap() > 0);
    let replay = super::support::run_completed(&request);
    assert_eq!(report["hit_receipts"], replay["hit_receipts"]);
    assert_eq!(report["total_damage_exact"], replay["total_damage_exact"]);

    request.seed = 999_999;
    let different_seed = super::support::run_completed(&request);
    assert_ne!(report["hit_receipts"], different_seed["hit_receipts"]);
    assert_eq!(
        different_seed["final_actor_states"],
        report["final_actor_states"]
    );
}
