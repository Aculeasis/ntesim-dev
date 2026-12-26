fn run_live_sakiri(source: &str) -> crate::simulation::SourceScenarioReport {
    let result = crate::simulation::PreparedSourceScenario::new(
        source,
        Default::default(),
        &Default::default(),
    )
    .unwrap()
    .run(42)
    .unwrap();
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    result
}

#[test]
fn sakiri_live_followups_distinguish_skill_normals_and_burst_swap() {
    let result = run_live_sakiri(
        "options stop=victory crit=fixed;
        mint char lvl=80/80 awakening=0 talent=1;
        sakiri char lvl=80/80 awakening=0 talent=1 start_energy=120;
        target hp=100000000 def=0 resist%=0; active sakiri;
        sakiri skill; sakiri attack:5; sakiri attack:2; sakiri burst; mint swap;",
    );
    let times: Vec<_> = result
        .request
        .actions
        .iter()
        .map(|action| action.timestamp_us())
        .collect();
    assert_eq!(
        times
            .windows(2)
            .map(|pair| pair[1] - pair[0])
            .collect::<Vec<_>>(),
        [
            1_666_573, 542_377, 749_342, 716_605, 707_760, 1_433_557, 549_715, 1_101_246,
            3_533_936,
        ],
    );
    super::assert_native_replay(&result);
}

#[test]
fn sakiri_return_uses_the_continuing_skill_or_admitted_support_gate() {
    for (delay_ms, burst_at) in [(700, 1_666_573), (1700, 2_100_000 + 1_776_119)] {
        let result = run_live_sakiri(&format!(
            "options stop=victory crit=fixed swap_delay=200ms;
            mint char lvl=80/80 awakening=0 talent=1 start_cycle=100;
            sakiri char lvl=80/80 awakening=0 talent=1 start_energy=120;
            target hp=100000000 def=0 resist%=0; active sakiri;
            sakiri skill; mint swap; delay({delay_ms}ms); sakiri swap; sakiri burst;"
        ));
        assert_eq!(
            result.request.actions[2].timestamp_us(),
            400_000 + delay_ms * 1000
        );
        assert_eq!(result.request.actions[3].timestamp_us(), burst_at);
        super::assert_native_replay(&result);
    }
}

#[test]
fn sakiri_exact_burst_after_return_can_interrupt_the_remaining_skill() {
    let result = run_live_sakiri(
        "options stop=victory crit=fixed swap_delay=200ms;
        sakiri char lvl=80/80 awakening=0 talent=8 start_energy=120;
        elyms char lvl=80/80 awakening=0 talent=8;
        target lvl=80 hp=100000000 resist%=0.2; active sakiri;
        sakiri skill; elyms swap; elyms skill; delay(750ms); sakiri swap;
        sakiri burst[after=60ms];",
    );
    assert_eq!(result.request.actions[4].timestamp_us(), 1_210_000);
    assert_eq!(
        result
            .report
            .hit_receipts
            .iter()
            .filter(|hit| hit.command_index == Some(0))
            .map(|hit| hit.time_us)
            .collect::<Vec<_>>(),
        [464_215]
    );
    super::assert_native_replay(&result);
}

#[test]
fn sakiri_live_qte_contact_settles_before_its_independent_switch_gate() {
    let result = run_live_sakiri(
        "options stop=victory crit=fixed;
        mint char lvl=80/80 awakening=0 talent=1 start_cycle=100;
        sakiri char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active mint;
        sakiri swap; mint swap;",
    );
    let qte = result
        .report
        .hit_receipts
        .iter()
        .find(|hit| {
            result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_Player_Sagiri_QTE1_Damage"
        })
        .unwrap();
    assert_eq!(qte.time_us, 1_249_921);
    assert_eq!(result.request.actions[1].timestamp_us(), 1_722_958);
    super::assert_native_replay(&result);

    let mut early = result.request;
    early.actions[1].set_timestamp_us(1_722_957);
    early.input_time_contexts.clear();
    let replay = crate::simulation::run_game_scenario_report(&early, &Default::default()).unwrap();
    let rejection = serde_json::to_value(replay.rejected_action).unwrap();
    assert_eq!(rejection["reason"]["until_us"], 1_722_958);
}

#[test]
fn sakiri_live_riposte_reaches_melee_four_or_cancels_pending_contact_with_skill() {
    let opening = "options stop=victory crit=fixed stamina_capacity=100 initial_stamina=100
        stamina_use_efficiency%=1 stamina_recovery_rate=10;
        sakiri char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active sakiri;
        sakiri dash[critical=true]; sakiri attack;";
    let continued = run_live_sakiri(&format!("{opening} sakiri attack;"));
    let riposte_start = continued.request.actions[1].timestamp_us();
    assert_eq!(
        continued.request.actions[2].timestamp_us(),
        riposte_start + 678_049
    );
    assert_eq!(
        continued.report.hit_receipts[0].time_us,
        riposte_start + 499_897
    );
    assert_eq!(continued.report.hit_receipts.len(), 4);
    assert!(continued.report.hit_receipts[1..].iter().all(|hit| {
        continued
            .report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id
            == "GE_Player_Sagiri_Melee5_Damage"
    }));
    super::assert_native_replay(&continued);

    let late = run_live_sakiri(&format!("{opening} wait(0.1); sakiri attack;"));
    assert_eq!(
        late.report
            .hit_metadata(&late.report.hit_receipts[1])
            .unwrap()
            .packet
            .damage_effect_id,
        "GE_Player_Sagiri_Melee1_Damage"
    );
    super::assert_native_replay(&late);

    let cancelled = run_live_sakiri(&format!("{opening} sakiri skill[after=0ms];"));
    assert_eq!(
        cancelled.request.actions[1].timestamp_us(),
        cancelled.request.actions[2].timestamp_us()
    );
    assert!(cancelled.report.hit_receipts.iter().all(|hit| {
        cancelled
            .report
            .hit_metadata(hit)
            .unwrap()
            .packet
            .damage_effect_id
            != "GE_Player_Sagiri_PerfectEvadeAttack_Damage"
    }));
    super::assert_native_replay(&cancelled);
}
