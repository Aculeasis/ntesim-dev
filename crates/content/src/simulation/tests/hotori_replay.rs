mod markers;
mod redirects;

use super::*;

const SKILL_TIME_US: u64 = 11_000_000;
const SWITCH_TO_ALLY_US: u64 = 12_500_000;
const SWITCH_TO_HOTORI_US: u64 = 14_400_000;
const RECORD_CLOSE_US: u64 = 16_167_475;
const BURST_TIME_US: u64 = 36_000_000;
const PLAYBACK_TIME_US: u64 = 40_216_431;

fn request() -> GameScenarioRequest {
    let mut req = sample_s1_request();
    req.actors[0].character_id = "character:1052".into();
    req.actors[0].weapon_id.clear();
    req.actors[0].gear_procs.clear();
    req.actors[0].set_id = None;
    req.actors[0].talent_levels = Some([1; 3]);
    req.actors[0].character_max_level = Some(80);
    req.actors[0].character_level = 80;
    req.actors[0].static_stats.base_atk = 1000;
    req.actors[0].static_stats.atk = Ratio {
        numerator: 1000,
        denominator: 1,
    };
    req.actors[0].static_stats.elemental_bonus = Ratio::zero();
    req.actors[0].static_stats.crit_rate = Ratio::zero();
    req.actors[0].initial_energy = 0;
    req.actors[0].energy_capacity = 120;
    req.targets[0].resistance = Ratio::zero();
    req.targets[0].level = 80;
    req.targets[0].hp_current = 10_000_000;
    // World's Tide keeps its resource deadline pending until Burst + 14.183s.
    req.relative_duration_us = 52_000_000;
    req.actions.clear();
    req
}

fn ally(slot: usize) -> GameActorConfig {
    let mut ally = sample_s1_request().actors[0].clone();
    ally.slot = slot;
    ally.initial_energy = 0;
    ally.weapon_id.clear();
    ally.gear_procs.clear();
    ally.set_id = None;
    ally.static_stats.crit_rate = Ratio::zero();
    ally
}

fn mint_ally(slot: usize) -> GameActorConfig {
    let mut mint = ally(slot);
    // The Mind Royale proc is source-bound to its weapon.
    mint.weapon_id = "weapon:fork_lingganzhongjiezhe".into();
    mint.gear_procs = vec![GearProcConfig::MindRoyaleEnergy {
        energy_grant: 18,
        cooldown_us: 20_000_000,
    }];
    mint
}

fn actor_ability(
    timestamp_us: u64,
    actor_index: usize,
    ability_id: &str,
    damage_effect_id: &str,
) -> GameActionCommand {
    GameActionCommand::InvokeAbility {
        timestamp_us,
        actor_index,
        ability_id: ability_id.into(),
        damage_effect_id: damage_effect_id.into(),
        array_index: 0,
        atk_rate: Ratio::one(),
        scaling_stat: crate::simulation::NativeScalingStat::Atk,
        energy_cost: 0,
        recovery_us: 0,
        cooldown_us: 0,
        hit_delay_us: 0,
    }
}

fn hotori_skill(timestamp_us: u64) -> GameActionCommand {
    actor_ability(
        timestamp_us,
        0,
        "GA_Jin_Skill",
        "GE_Player_Jin_Skill1_Damage",
    )
}

fn hotori_burst(timestamp_us: u64) -> GameActionCommand {
    actor_ability(
        timestamp_us,
        0,
        "GA_Jin_UltraSkill",
        "GE_Player_Jin_UltraSkill1_Damage",
    )
}

fn mint_skill(timestamp_us: u64, actor_index: usize) -> GameActionCommand {
    GameActionCommand::InvokeAbility {
        timestamp_us,
        actor_index,
        ability_id: "GA_Mint019_Skill".into(),
        damage_effect_id: "GE_Player_Mint_Skill1_Damage_New".into(),
        array_index: 7,
        atk_rate: Ratio {
            numerator: 771,
            denominator: 500,
        },
        scaling_stat: crate::simulation::NativeScalingStat::Atk,
        energy_cost: 0,
        recovery_us: 1_200_000,
        cooldown_us: 0,
        hit_delay_us: 0,
    }
}

use crate::simulation::tests::support::switch;

fn trace_events<'a>(report: &'a serde_json::Value, kind: &str) -> Vec<&'a serde_json::Value> {
    report["trace"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["event_kind"] == kind)
        .collect()
}

fn assert_hotori_playback_grants_and_hits(report: &serde_json::Value) {
    // The recorded cast granted 18 energy at 13s and set a 20s ICD. Playback
    // is past the 33s ready deadline, so the live cast grants again.
    let grants = trace_events(report, "mind_royale_energy");
    assert_eq!(grants.len(), 2);
    for (grant, time) in grants.iter().zip([13_000_000, PLAYBACK_TIME_US]) {
        assert_eq!(grant["time_us"], time);
        assert_eq!(grant["energy_change"]["source"], "mind_royale");
        assert_eq!(grant["energy_change"]["source_actor_index"], 1);
        assert_eq!(grant["energy_change"]["recipient_actor_index"], 1);
        assert_eq!(grant["energy_change"]["gross"], 18);
    }

    let hits = report["hit_receipts"].as_array().unwrap();
    // Mint's two authored packets then their two replayed copies; the replay
    // keeps the .365246s second-hit stagger.
    let ally_hits: Vec<_> = hits.iter().filter(|hit| hit["actor_index"] == 1).collect();
    assert_eq!(ally_hits.len(), 4);
    let (authored, replayed) = ally_hits.split_at(2);
    assert_eq!(authored[0]["time_us"], 13_200_178);
    assert_eq!(authored[1]["time_us"], 13_565_424);
    assert_eq!(replayed[0]["time_us"], PLAYBACK_TIME_US + 200_178);
    assert_eq!(replayed[1]["time_us"], PLAYBACK_TIME_US + 565_424);
    for (recorded_hit, replay_hit) in authored.iter().zip(replayed) {
        assert_eq!(
            crate::simulation::tests::support::hit_metadata(report, replay_hit)["packet"]["damage_effect_id"],
            "GE_Player_Mint_Skill1_Damage_New"
        );
        assert_eq!(
            crate::simulation::tests::support::hit_metadata(report, replay_hit)["packet"]["damage_effect_id"],
            crate::simulation::tests::support::hit_metadata(report, recorded_hit)["packet"]["damage_effect_id"]
        );
        assert_eq!(
            replay_hit["non_crit_damage"],
            recorded_hit["non_crit_damage"]
        );
        assert_eq!(replay_hit["command_index"], recorded_hit["command_index"]);
    }
    // Playback is not an admission, so it must not produce another record.
    assert_eq!(trace_events(report, "hotori_record_slot").len(), 1);
}

#[test]
fn hotori_records_redirect_skill_and_replays_it_against_live_ally_state() {
    let mut req = request();
    req.actors.push(mint_ally(1));
    req.actions = vec![
        hotori_skill(SKILL_TIME_US),
        switch(12_500_000, 1),
        mint_skill(13_000_000, 1),
        switch(14_400_000, 0),
        hotori_burst(BURST_TIME_US),
    ];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{}",
        report["halt_diagnostic"]
    );
    // 7 Present Replay hits, 2 authored Mint Skill packets, 10 World's Tide
    // packets and the 2 replayed Mint Skill packets.
    assert_eq!(report["hits_settled"], 21);

    let records = trace_events(&report, "hotori_record_slot");
    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["time_us"], 13_000_000);
    assert_eq!(records[0]["from_actor"], 1);
    assert_eq!(records[0]["data"]["ability_id"], "GA_Mint019_Skill");
    assert_eq!(
        records[0]["data"]["damage_effect_id"],
        "GE_Player_Mint_Skill1_Damage_New"
    );

    let clears = trace_events(&report, "hotori_replay_clear");
    assert_eq!(clears.len(), 1);
    assert_eq!(clears[0]["time_us"], PLAYBACK_TIME_US);
    assert_eq!(clears[0]["data"]["count"], 1);

    let dispatches = trace_events(&report, "hotori_replay_dispatch");
    assert_eq!(dispatches.len(), 1);
    assert_eq!(dispatches[0]["time_us"], PLAYBACK_TIME_US);
    assert_eq!(dispatches[0]["from_actor"], 1);
    assert_eq!(dispatches[0]["data"]["ability_id"], "GA_Mint019_Skill");
    assert_eq!(
        dispatches[0]["data"]["damage_effect_id"],
        "GE_Player_Mint_Skill1_Damage_New"
    );
    assert_eq!(dispatches[0]["data"]["completes_at_us"], 40_216_431);

    assert_hotori_playback_grants_and_hits(&report);
    assert_eq!(
        report,
        run_game_scenario(&req, &ExecutionLimits::default()).unwrap()
    );

    // A longer Mind Royale cooldown keeps the playback grant inside the ICD.
    let mut icd = request();
    let mut mint = mint_ally(1);
    mint.gear_procs = vec![GearProcConfig::MindRoyaleEnergy {
        energy_grant: 18,
        cooldown_us: 30_000_000,
    }];
    icd.actors.push(mint);
    icd.actions = req.actions.clone();
    let icd_report = run_game_scenario(&icd, &ExecutionLimits::default()).unwrap();
    let icd_grants = trace_events(&icd_report, "mind_royale_energy");
    assert_eq!(icd_grants.len(), 1);
    assert_eq!(icd_grants[0]["time_us"], 13_000_000);
}

#[test]
fn hotori_recording_window_is_half_open_and_needs_redirect_inputs() {
    // Hotori's own Skill recovery lasts until 12.4086605, so the earliest
    // reachable allied admission is just inside the window; the close bound is
    // half-open. The open bound is covered by the admission interior checks.
    for (timestamp, expected) in [
        (12_500_000, 1),
        (RECORD_CLOSE_US - 1, 1),
        (RECORD_CLOSE_US, 0),
        (17_000_000, 0),
    ] {
        let mut req = request();
        req.relative_duration_us = 20_000_000;
        req.actors.push(mint_ally(1));
        req.actions = vec![
            hotori_skill(SKILL_TIME_US),
            switch(12_500_000, 1),
            mint_skill(timestamp, 1),
        ];
        let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
        assert_eq!(
            report["execution_completed"], true,
            "{}",
            report["halt_diagnostic"]
        );
        let records = trace_events(&report, "hotori_record_slot");
        assert_eq!(records.len(), expected, "timestamp {timestamp}");
        if expected == 1 {
            assert_eq!(records[0]["time_us"], timestamp);
        }
    }

    let mut melee = request();
    melee.relative_duration_us = 20_000_000;
    melee.actors.push(mint_ally(1));
    melee.actions = vec![
        hotori_skill(SKILL_TIME_US),
        switch(12_500_000, 1),
        GameActionCommand::InvokeAbility {
            timestamp_us: 13_000_000,
            actor_index: 1,
            ability_id: "GA_Mint019_Melee".into(),
            damage_effect_id: "GE_Player_Mint_Melee1_Damage_New".into(),
            array_index: 7,
            atk_rate: Ratio {
                numerator: 89,
                denominator: 500,
            },
            scaling_stat: crate::simulation::NativeScalingStat::Atk,
            energy_cost: 0,
            recovery_us: 0,
            cooldown_us: 0,
            hit_delay_us: 0,
        },
    ];
    let report = run_game_scenario(&melee, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{}",
        report["halt_diagnostic"]
    );
    assert_eq!(trace_events(&report, "hotori_record_slot").len(), 0);
}

#[test]
fn hotori_recording_keeps_one_slot_per_owner_and_at_most_three_owners() {
    let mut dedupe = request();
    dedupe.actors[0].initial_cycle = 100;
    let mut nanally = ally(1);
    nanally.character_id = "character:1010".into();
    dedupe.actors.push(nanally);
    dedupe.actions = vec![
        hotori_skill(SKILL_TIME_US),
        switch(SWITCH_TO_ALLY_US, 1),
        GameActionCommand::InvokeAbility {
            timestamp_us: 14_000_000,
            actor_index: 1,
            ability_id: "GA_Nanally_Skill".into(),
            damage_effect_id: "GE_Player_Nanally_Skill1_Damage".into(),
            array_index: 0,
            atk_rate: Ratio::one(),
            scaling_stat: crate::simulation::NativeScalingStat::Atk,
            energy_cost: 0,
            recovery_us: 0,
            cooldown_us: 0,
            hit_delay_us: 0,
        },
        switch(16_000_000, 0),
        hotori_burst(BURST_TIME_US),
    ];
    let report = super::support::run_completed(&dedupe);
    let records = trace_events(&report, "hotori_record_slot");
    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["time_us"], SWITCH_TO_ALLY_US);
    assert_eq!(records[0]["from_actor"], 1);
    assert_eq!(records[0]["data"]["ability_id"], "GA_Nanally_QTE");
    assert!(
        report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|hit| crate::simulation::tests::support::hit_metadata(&report, hit)["action"]["ability_id"] == "GA_Nanally_Skill")
    );
    assert_eq!(trace_events(&report, "hotori_replay_dispatch").len(), 1);

    // Every adjacent swap spends the outgoing actor's initial Cycle.
    let mut capped = request();
    capped.actors[0].initial_cycle = 100;
    for (slot, id) in [
        (1, "character:1019"),
        (2, "character:1003"),
        (3, "character:1054"),
    ] {
        let mut actor = ally(slot);
        actor.character_id = id.into();
        actor.initial_cycle = 100;
        capped.actors.push(actor);
    }
    capped.actions = vec![
        hotori_skill(SKILL_TIME_US),
        switch(12_500_000, 1),
        switch(14_250_000, 2),
        switch(15_800_000, 3),
        switch(18_000_000, 0),
        hotori_burst(BURST_TIME_US),
    ];
    let report = super::support::run_completed(&capped);
    let records = trace_events(&report, "hotori_record_slot");
    assert_eq!(records.len(), 3);
    for (record, (owner, ability)) in records.iter().zip([
        (1, "GA_Mint019_QTE"),
        (2, "GA_Sagiri_QTE"),
        (3, "GA_Daffodill_QTE"),
    ]) {
        assert_eq!(record["from_actor"], owner);
        assert_eq!(record["data"]["ability_id"], ability);
    }
    let dispatches = trace_events(&report, "hotori_replay_dispatch");
    assert_eq!(dispatches.len(), 3);
    for (dispatch, owner) in dispatches.iter().zip([1, 2, 3]) {
        assert_eq!(dispatch["from_actor"], owner);
        assert_eq!(dispatch["time_us"], PLAYBACK_TIME_US);
    }
}

#[test]
fn hotori_playback_skips_defeated_recorded_owners() {
    let mut req = request();
    req.actors.push(mint_ally(1));
    req.actions = vec![
        hotori_skill(SKILL_TIME_US),
        switch(12_500_000, 1),
        mint_skill(13_000_000, 1),
        switch(14_400_000, 0),
        hotori_burst(BURST_TIME_US),
    ];
    req.incoming_damage_events = vec![crate::simulation::GameActorDamageEvent {
        timestamp_us: 20_000_000,
        actor_index: 1,
        delivered_damage: 20_000,
    }];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{}",
        report["halt_diagnostic"]
    );
    assert_eq!(report["final_actor_states"][1]["hp"], 0);
    assert_eq!(trace_events(&report, "hotori_record_slot").len(), 1);
    let skipped = trace_events(&report, "hotori_replay_skipped");
    assert_eq!(skipped.len(), 1);
    assert_eq!(skipped[0]["data"]["reason"], "owner_defeated");
    assert_eq!(trace_events(&report, "mind_royale_energy").len(), 1);
    assert!(
        report["hit_receipts"]
            .as_array()
            .unwrap()
            .iter()
            .all(|hit| !(hit["actor_index"] == 1 && hit["time_us"] == PLAYBACK_TIME_US))
    );
}

#[test]
fn hotori_new_present_replay_clears_the_previous_recording() {
    let mut req = request();
    req.relative_duration_us = 42_000_000;
    req.actors.push(mint_ally(1));
    req.actions = vec![
        hotori_skill(SKILL_TIME_US),
        switch(SWITCH_TO_ALLY_US, 1),
        mint_skill(13_000_000, 1),
        switch(SWITCH_TO_HOTORI_US, 0),
        // A second Present Replay clears the first store and opens a new
        // five-second window.
        hotori_skill(36_000_000),
        switch(37_500_000, 1),
        mint_skill(38_000_000, 1),
    ];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{}",
        report["halt_diagnostic"]
    );
    let records = trace_events(&report, "hotori_record_slot");
    assert_eq!(records.len(), 2);
    for (record, time) in records.iter().zip([13_000_000, 38_000_000]) {
        assert_eq!(record["time_us"], time);
        assert_eq!(record["data"]["slot"], 0);
    }
    assert_eq!(trace_events(&report, "hotori_replay_dispatch").len(), 0);
}

#[test]
fn hotori_records_and_replays_engine_dispatched_support_entries() {
    assert_replayed_support(
        "character:1010",
        "GA_Nanally_QTE",
        "GE_Player_Nanally_QTE1_Damage",
        40_882_841,
    );
    assert_replayed_support(
        "character:1057",
        "GA_Akane_QTE",
        "GE_Player_Akane_QTE_Damage",
        PLAYBACK_TIME_US + 704_643,
    );
    assert_replayed_support(
        "character:1090",
        "GA_Elyms_QTE",
        "GE_Player_Elyms_QTE_Damage",
        PLAYBACK_TIME_US + 747_546,
    );
    assert_replayed_support(
        "character:1071",
        "GA_Chaos071_QTE",
        "GE_Player_Chaos_QTE1_Damage",
        PLAYBACK_TIME_US + 704_643,
    );
}

fn assert_replayed_support(character: &str, ability: &str, packet: &str, hit_us: u64) {
    let mut req = request();
    req.actors[0].initial_cycle = 100;
    let mut support = ally(1);
    support.character_id = character.into();
    req.actors.push(support);
    req.actions = vec![
        hotori_skill(SKILL_TIME_US),
        switch(13_000_000, 1),
        switch(14_400_000, 0),
        hotori_burst(BURST_TIME_US),
    ];
    if character == "character:1090" {
        // Hotori and Elyms share an element. Trigger Support from Mint.
        req.actors[0].initial_cycle = 0;
        let mut mint = ally(2);
        mint.initial_cycle = 100;
        req.actors.push(mint);
        req.actions.insert(1, switch(12_000_000, 2));
    }
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{}",
        report["halt_diagnostic"]
    );
    assert_eq!(trace_events(&report, "support_dispatch").len(), 1);
    let records = trace_events(&report, "hotori_record_slot");
    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["time_us"], 13_000_000);
    assert_eq!(records[0]["from_actor"], 1);
    assert_eq!(records[0]["data"]["ability_id"], ability);
    assert_eq!(records[0]["data"]["damage_effect_id"], packet);
    let dispatches = trace_events(&report, "hotori_replay_dispatch");
    assert_eq!(dispatches.len(), 1);
    assert_eq!(dispatches[0]["data"]["completes_at_us"], hit_us);
    let replay_hits: Vec<_> = report["hit_receipts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| hit["actor_index"] == 1 && hit["time_us"] == hit_us)
        .collect();
    assert_eq!(replay_hits.len(), 1);
    assert_eq!(
        crate::simulation::tests::support::hit_metadata(&report, replay_hits[0])["packet"]["damage_effect_id"],
        packet
    );
}

#[test]
fn replayed_exe_skill_does_not_lock_the_first_normal_after_time_stop() {
    use crate::characters::exe;

    let mut req = request();
    let mut owner = ally(1);
    owner.character_id = exe::ID.into();
    owner.talent_levels = Some([1; 3]);
    req.actors.push(owner);
    req.actions = vec![
        hotori_skill(SKILL_TIME_US),
        switch(SWITCH_TO_ALLY_US, 1),
        actor_ability(13_000_000, 1, exe::SKILL, exe::REDIRECT),
        switch(16_000_000, 0),
        hotori_burst(BURST_TIME_US),
        // Time Stop expires at 50.183333 s. Exe's real Skill ended before Burst.
        switch(50_400_000, 1),
        actor_ability(50_600_000, 1, exe::MELEE, exe::NORMAL),
    ];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{}",
        report["halt_diagnostic"]
    );
    let hits = report["hit_receipts"].as_array().unwrap();
    for (time, effect) in [
        (PLAYBACK_TIME_US + 250_138, exe::REDIRECT),
        (50_816_613, exe::NORMAL),
    ] {
        assert!(hits.iter().any(|hit| {
            hit["actor_index"] == 1
                && hit["time_us"] == time
                && support::hit_metadata(&report, hit)["packet"]["damage_effect_id"] == effect
        }));
    }
}

#[test]
fn hotori_replay_delivers_the_native_packet_train() {
    let mut req = request();
    req.actors[0].talent_levels = None;
    req.actors.push(ally(1));
    req.actions = vec![
        hotori_skill(SKILL_TIME_US),
        switch(SWITCH_TO_ALLY_US, 1),
        mint_skill(13_000_000, 1),
        switch(SWITCH_TO_HOTORI_US, 0),
        hotori_burst(BURST_TIME_US),
    ];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{}",
        report["halt_diagnostic"]
    );
    assert_eq!(report["hits_settled"], 21);
}

#[test]
fn hotori_playback_without_records_does_not_touch_the_replay_model() {
    let mut req = request();
    req.relative_duration_us = 36_000_000;
    req.actions = vec![hotori_burst(20_000_000)];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{}",
        report["halt_diagnostic"]
    );
    assert_eq!(report["hits_settled"], 10);
    assert_eq!(trace_events(&report, "hotori_replay_clear").len(), 0);
    assert_eq!(trace_events(&report, "hotori_replay_dispatch").len(), 0);
    assert_eq!(
        report["trace"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|event| event["event_kind"] == "hotori_time_stop_enter")
            .count(),
        1
    );
}

#[test]
fn hotori_replayed_support_does_not_arm_akanes_next_field_entry() {
    let source = "options stop=victory crit=fixed;
        hotori char lvl=80/80 awakening=0 talent=8 start_cycle=100;
        akane char lvl=80/80 awakening=0 talent=8;
        target hp=1000000000 def=0 resist%=0; active hotori;
        hotori skill; wait_until(2); akane swap; wait_until(5); hotori swap;
        wait_until(25); hotori burst; wait(16);
        if .akane.res.string != 8 { let fail = 1 / 0; } akane attack;";
    let result = super::support::run_source(source);
    super::support::assert_completed_source(&result);
    assert_eq!(
        result
            .report
            .trace
            .iter()
            .filter(|e| e.event_kind == "hotori_replay_dispatch")
            .count(),
        1
    );
    let command = result.request.actions.len() - 1;
    let start = result.request.actions[command].timestamp_us();
    let first = result
        .report
        .hit_receipts
        .iter()
        .find(|h| h.command_index == Some(command))
        .unwrap();
    // Ordinary Normal 1, without a new qualifying Support.
    assert_eq!(first.time_us - start, 133_639);
    super::assert_native_replay(&result);
}

#[test]
fn hotori_replayed_zero_skill_consumes_one_extra_hit_per_cast() {
    for (gender, kit) in [("", "046"), ("gender=female", "051")] {
        let result = super::support::run_completed_source(&format!(
            "options duration=45 crit=fixed;
            hotori char lvl=80/80 awakening=0 talent=8;
            zero char lvl=80/80 {gender} awakening=6 talent=8;
            target lvl=80 hp=1000000000 def=0 resist%=0; target lvl=80 hp=1000000000 def=0 resist%=0;
            active hotori; hotori skill; wait_until(2); zero swap; zero skill;
            wait_until(7); hotori swap; wait_until(26); hotori burst; wait(50);",
        ));
        let report = &result.report;
        let extra = format!("GE_Player_Female{kit}_Skill_Kill_Damage_lv2");
        let extras: Vec<_> = report
            .hit_receipts
            .iter()
            .filter(|hit| {
                report.metadata_catalog[hit.metadata_id]
                    .packet
                    .damage_effect_id
                    == extra
            })
            .collect();
        assert_eq!(extras.len(), 2);
        assert_eq!(extras[0].command_index, extras[1].command_index);
        assert!(extras[0].time_us < 26_000_000 && extras[1].time_us > 26_000_000);
        super::assert_native_replay(&result);
    }
}

#[test]
fn hotori_replayed_support_renews_a_word_and_pays_the_malice_marker() {
    for (outgoing, owner, query) in [
        ("mint", "baicang", ".baicang.res.words != 1"),
        ("lacrimosa", "blackbird", ".blackbird.res.malice != 60"),
    ] {
        // The first Word has expired. Malice starts at 20 and each Support grants 20.
        let result=super::support::run_completed_source(&format!(
            "options duration=55 crit=fixed;
            hotori char lvl=80/80 awakening=0 talent=8;
            {outgoing} char lvl=80/80 awakening=0 talent=8 start_cycle=100;
            {owner} char lvl=80/80 awakening=0 talent=8;
            target hp=1000000000 def=0 resist%=0; target hp=1000000000 def=0 resist%=0;
            active hotori; hotori skill; wait_until(2); {outgoing} swap; wait_until(4); {owner} swap;
            wait_until(7); hotori swap; wait_until(26); hotori burst; wait(16);
            if {query} {{ let fail=1/0; }} wait(60);"
        ));
        super::assert_native_replay(&result);
    }
}

#[test]
fn hotori_replayed_support_activates_baicang_silence_without_advancing_its_timer() {
    let result = super::support::run_completed_source(
        "options duration=45 swap_delay=200ms crit=fixed;
         baicang char lvl=80/80 awakening=[4] talent=8;
         mint char lvl=80/80 awakening=0 talent=8 start_cycle=100;
         hotori char lvl=80/80 awakening=0 talent=8;
         target hp=1000000000 def=1080 resist%=0.2;
         active hotori;
         hotori skill; wait_until(2); mint swap; wait_until(4); baicang swap;
         wait_until(21); baicang burst; hotori burst; wait(50);",
    );
    let report = &result.report;
    let stop = report.timer_pauses.as_ref().unwrap().last().unwrap();
    assert_eq!(
        stop.kind,
        ntesim_core::kernel::timing::ModePauseKind::ActiveStop
    );
    // The original Silence expired before the domain. The replay creates a
    // fresh Word inside Time Stop. It survives the end of the field.
    let times = |effect: &str| {
        report
            .hit_receipts
            .iter()
            .filter(|hit| report.hit_metadata(hit).unwrap().packet.damage_effect_id == effect)
            .map(|hit| hit.time_us)
            .collect::<Vec<_>>()
    };
    let qte = times("GE_Player_Cang_QTE_Damage");
    assert_eq!(qte.len(), 2);
    assert!((stop.start_absolute_us..stop.end_absolute_us).contains(&qte[1]));
    let impact = stop.end_absolute_us + 1_400_000;
    assert_eq!(times("GE_Player_Cang_WorldA_Damage"), [impact]);
    assert_eq!(report.healing_receipts.len(), 1);
    assert_eq!(report.healing_receipts[0].time_us, impact);
    super::assert_native_replay(&result);
}

#[test]
fn hotori_replayed_blackbird_skill_rearms_the_controller_and_grants_malice() {
    let result = super::support::run_completed_source(
        "options duration=80 crit=fixed;
        hotori char lvl=80/80 awakening=0 talent=8;
        blackbird char lvl=80/80 awakening=0 talent=8;
        exe char lvl=80/80 awakening=0 talent=8;
        mint char lvl=80/80 awakening=0 talent=8;
        target hp=1000000000 def=0 resist%=0; active hotori; hotori skill; wait_until(2);
        blackbird swap; blackbird skill; wait_until(5); mint swap;
        repeat 5 { mint attack; wait(2); }
        wait_until(25); hotori swap; wait_until(26); hotori burst; wait(16); mint swap;
        repeat 6 { mint attack; wait(2); } wait(80);",
    );
    let report = &result.report;
    let mut birds = [0usize; 2];
    for hit in &report.hit_receipts {
        if report.metadata_catalog[hit.metadata_id]
            .packet
            .damage_effect_id
            == "GE_Player_BlackBird_SkillAssist_Damage"
        {
            birds[usize::from(hit.time_us > 26_000_000)] += 1;
        }
    }
    assert_eq!(birds, [5, 3]);
    let mut stacks = [0; 2];
    for event in &report.trace {
        if event.event_kind == "exe_burst_overclock" {
            stacks[usize::from(event.time_us > 26_000_000)] += 1;
        }
    }
    assert_eq!(stacks, [2, 2]);
    let ntesim_core::kernel::state::ResourcePoolSummary::Exact(malice) =
        &report.final_actor_states[1].fractional_resources["blackbird.malice"]
    else {
        panic!("Blackbird requires an exact Malice pool");
    };
    assert_eq!(malice.granted, ExactFraction::new(100, 1).unwrap());
    assert_eq!(malice.overflow, ExactFraction::new(40, 1).unwrap());
    super::assert_native_replay(&result);
}

#[test]
fn hotori_replayed_sakiri_float_resets_once_even_with_two_targets() {
    let mut req = request();
    let mut sakiri = super::sakiri_actions::request().actors.remove(0);
    sakiri.slot = 1;
    sakiri.awakening = ntesim_data::AwakeningSelection::prefix(5);
    req.actors.push(sakiri);
    req.targets[0].control_immune = false;
    req.targets[0].airborne_until_us = 45_000_000;
    req.targets.push(GameTargetConfig {
        target_index: 1,
        ..req.targets[0].clone()
    });
    req.actions = vec![
        hotori_skill(SKILL_TIME_US),
        switch(SWITCH_TO_ALLY_US, 1),
        actor_ability(
            13_000_000,
            1,
            "GA_Sagiri_Skill",
            "GE_Player_Sagiri_Skill3_Damage",
        ),
        switch(SWITCH_TO_HOTORI_US, 0),
        hotori_burst(BURST_TIME_US),
    ];
    let report = run_game_scenario(&req, &ExecutionLimits::default()).unwrap();
    assert_eq!(
        report["execution_completed"], true,
        "{}",
        report["halt_diagnostic"]
    );
    assert_eq!(trace_events(&report, "hotori_replay_dispatch").len(), 1);
    assert_eq!(trace_events(&report, "sakiri_a5_reset").len(), 2);
}
