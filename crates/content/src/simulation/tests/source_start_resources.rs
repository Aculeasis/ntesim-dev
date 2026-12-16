use crate::simulation::{PreparedSourceScenario, SourceScenarioReport};

use crate::simulation::tests::support::run_source as run;

fn assert_replay(result: &SourceScenarioReport) {
    let native =
        crate::simulation::run_game_scenario_report(&result.request, &Default::default()).unwrap();
    let actual = serde_json::to_value(&result.report).unwrap();
    let native = serde_json::to_value(native).unwrap();
    for (key, value) in actual.as_object().unwrap() {
        assert_eq!(value, &native[key], "native replay mismatch on {key}");
    }
}

#[test]
fn source_adler_start_karma_and_query_consumption() {
    let script = "options stop=victory crit=fixed;
        adler char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_karma=15;
        target hp=100000000 def=0 resist%=0; active adler;
        if .adler.res.karma!=15 {let assertion_failure=1/0;}
        adler skill;
        if .adler.res.karma!=0 {let assertion_failure=1/0;}";
    let result = run(script);
    assert!(
        result.report.success && result.report.execution_completed,
        "diag: {:?}, halt: {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    assert_replay(&result);
}

#[test]
fn source_adler_start_karma_validation() {
    for valid in ["start_karma=0", "start_karma=20", "start_karma=10"] {
        let script = format!(
            "options duration=1 crit=fixed;
            adler char lvl=80/80 awakening=0 talent=1,1,1 qte=1 {valid};
            target hp=1000 def=0 resist%=0; active adler;"
        );
        assert!(
            PreparedSourceScenario::new(&script, Default::default(), &Default::default()).is_ok()
        );
    }

    for invalid in ["start_karma=21", "start_karma=0.5", "start_karma=-1"] {
        let script = format!(
            "options duration=1 crit=fixed;
            adler char lvl=80/80 awakening=0 talent=1,1,1 qte=1 {invalid};
            target hp=1000 def=0 resist%=0; active adler;"
        );
        assert!(
            PreparedSourceScenario::new(&script, Default::default(), &Default::default()).is_err()
        );
    }

    let script = "options duration=1 crit=fixed;
        adler char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_karma=21;
        target hp=1000 def=0 resist%=0; active adler;";
    let errors = PreparedSourceScenario::new(script, Default::default(), &Default::default())
        .err()
        .unwrap();
    assert!(
        errors
            .iter()
            .any(|e| e.message.contains("Adler Karma must be integral in 0..20.")),
        "{:?}",
        errors
    );

    let non_adler = "options duration=1 crit=fixed;
        mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_karma=0;
        target hp=1000 def=0 resist%=0; active mint;";
    let errors = PreparedSourceScenario::new(non_adler, Default::default(), &Default::default())
        .err()
        .unwrap();
    assert!(
        errors.iter().any(|e| e
            .message
            .contains("start_karma is only supported by Adler.")),
        "{:?}",
        errors
    );
}

#[test]
fn source_edgar_start_keys_and_burst_clearing() {
    let script = "options stop=victory crit=fixed;
        edgar char lvl=80/80 awakening=0 talent=8,8,8 qte=8 start_keys=2 start_energy=100;
        target hp=100000000 def=0 resist%=0; active edgar;
        if .edgar.res.keys!=2 {let assertion_failure=1/0;}
        edgar burst;
        wait_until(5);
        if .edgar.res.keys!=0 {let assertion_failure=1/0;}";
    let result = run(script);
    assert!(
        result.report.success && result.report.execution_completed,
        "diag: {:?}, halt: {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    assert_replay(&result);
}

#[test]
fn source_edgar_start_keys_validation() {
    for valid in ["start_keys=0", "start_keys=3", "start_keys=1"] {
        let script = format!(
            "options duration=1 crit=fixed;
            edgar char lvl=80/80 awakening=0 talent=1,1,1 qte=1 {valid};
            target hp=1000 def=0 resist%=0; active edgar;"
        );
        assert!(
            PreparedSourceScenario::new(&script, Default::default(), &Default::default()).is_ok()
        );
    }

    for invalid in ["start_keys=4", "start_keys=1.5", "start_keys=-1"] {
        let script = format!(
            "options duration=1 crit=fixed;
            edgar char lvl=80/80 awakening=0 talent=1,1,1 qte=1 {invalid};
            target hp=1000 def=0 resist%=0; active edgar;"
        );
        assert!(
            PreparedSourceScenario::new(&script, Default::default(), &Default::default()).is_err()
        );
    }

    let script = "options duration=1 crit=fixed;
        edgar char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_keys=4;
        target hp=1000 def=0 resist%=0; active edgar;";
    let errors = PreparedSourceScenario::new(script, Default::default(), &Default::default())
        .err()
        .unwrap();
    assert!(
        errors
            .iter()
            .any(|e| e.message.contains("Edgar Keys must be integral in 0..3.")),
        "{:?}",
        errors
    );

    let non_edgar = "options duration=1 crit=fixed;
        mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_keys=0;
        target hp=1000 def=0 resist%=0; active mint;";
    let errors = PreparedSourceScenario::new(non_edgar, Default::default(), &Default::default())
        .err()
        .unwrap();
    assert!(
        errors
            .iter()
            .any(|e| e.message.contains("start_keys is only supported by Edgar.")),
        "{:?}",
        errors
    );
}

#[test]
fn source_chiz_start_stocks_and_time_refill() {
    let script = "options stop=victory crit=fixed;
        chiz char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_skill_stocks=1;
        target hp=100000000 def=0 resist%=0; active chiz;
        if .chiz.res.skill_stocks!=1 {let assertion_failure=1/0;}
        wait_until(3);
        if .chiz.res.skill_stocks!=2 {let assertion_failure=1/0;}
        wait_until(6);
        if .chiz.res.skill_stocks!=3 {let assertion_failure=1/0;}";
    let result = run(script);
    assert!(
        result.report.success && result.report.execution_completed,
        "diag: {:?}, halt: {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    assert_replay(&result);
}

#[test]
fn source_chiz_empty_skill_waits_only_for_the_next_stock() {
    let result = run("options stop=victory crit=fixed;
        chiz char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_skill_stocks=1;
        target hp=100000000 def=0 resist%=0; active chiz;
        wait(0.5);
        if !.chiz.skill.ready || .chiz.skill.cd {let fail=1/0;}
        chiz skill;
        if .chiz.skill.ready || .chiz.skill.cd+.time!=3 {let fail=1/0;}
        wait(.chiz.skill.cd-0.000001);
        if .chiz.skill.ready || .chiz.skill.cd!=0.000001 {let fail=1/0;}
        wait(0.000001);
        if !.chiz.skill.ready || .chiz.skill.cd {let fail=1/0;}
        chiz skill;
        if .chiz.skill.ready || .chiz.skill.cd+.time!=6 {let fail=1/0;}");
    assert!(result.report.success, "{:?}", result.diagnostic);
    assert_replay(&result);
}

#[test]
fn source_chiz_start_stocks_validation() {
    for valid in [
        "start_skill_stocks=0",
        "start_skill_stocks=3",
        "start_skill_stocks=2",
    ] {
        let script = format!(
            "options duration=1 crit=fixed;
            chiz char lvl=80/80 awakening=0 talent=1,1,1 qte=1 {valid};
            target hp=1000 def=0 resist%=0; active chiz;"
        );
        assert!(
            PreparedSourceScenario::new(&script, Default::default(), &Default::default()).is_ok()
        );
    }

    for invalid in [
        "start_skill_stocks=4",
        "start_skill_stocks=0.5",
        "start_skill_stocks=-1",
        "start_stocks=1",
    ] {
        let script = format!(
            "options duration=1 crit=fixed;
            chiz char lvl=80/80 awakening=0 talent=1,1,1 qte=1 {invalid};
            target hp=1000 def=0 resist%=0; active chiz;"
        );
        assert!(
            PreparedSourceScenario::new(&script, Default::default(), &Default::default()).is_err()
        );
    }

    let script = "options duration=1 crit=fixed;
        chiz char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_skill_stocks=4;
        target hp=1000 def=0 resist%=0; active chiz;";
    let errors = PreparedSourceScenario::new(script, Default::default(), &Default::default())
        .err()
        .unwrap();
    assert!(
        errors
            .iter()
            .any(|e| e.message.contains("Chiz stocks must be integral in 0..3.")),
        "{:?}",
        errors
    );

    let non_chiz = "options duration=1 crit=fixed;
        mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_skill_stocks=0;
        target hp=1000 def=0 resist%=0; active mint;";
    let errors = PreparedSourceScenario::new(non_chiz, Default::default(), &Default::default())
        .err()
        .unwrap();
    assert!(
        errors.iter().any(|e| e
            .message
            .contains("start_skill_stocks is only supported by Chiz.")),
        "{:?}",
        errors
    );
}

#[test]
fn source_zankou_start_kindling_and_burst_consumption() {
    let script = "options stop=victory crit=fixed;
        zankou char lvl=80/80 awakening=2 talent=8,8,8 qte=8 start_kindling=1 start_energy=120;
        target hp=100000000 def=0 resist%=0; active zankou;
        if .zankou.res.kindling!=1 {let assertion_failure=1/0;}
        zankou burst;
        wait_until(3);
        if .zankou.res.kindling!=0 {let assertion_failure=1/0;}";
    let result = run(script);
    assert!(
        result.report.success && result.report.execution_completed,
        "diag: {:?}, halt: {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    assert_replay(&result);
}

#[test]
fn source_zankou_start_kindling_validation() {
    for valid in ["start_kindling=0", "start_kindling=1"] {
        let script = format!(
            "options duration=1 crit=fixed;
            zankou char lvl=80/80 awakening=0 talent=1,1,1 qte=1 {valid};
            target hp=1000 def=0 resist%=0; active zankou;"
        );
        assert!(
            PreparedSourceScenario::new(&script, Default::default(), &Default::default()).is_ok()
        );
    }

    for invalid in [
        "start_kindling=0.5",
        "start_kindling=-1",
        "start_kindling=2",
    ] {
        let script = format!(
            "options duration=1 crit=fixed;
            zankou char lvl=80/80 awakening=0 talent=1,1,1 qte=1 {invalid};
            target hp=1000 def=0 resist%=0; active zankou;"
        );
        assert!(
            PreparedSourceScenario::new(&script, Default::default(), &Default::default()).is_err()
        );
    }

    let script = "options duration=1 crit=fixed;
        zankou char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_kindling=0.5;
        target hp=1000 def=0 resist%=0; active zankou;";
    let errors = PreparedSourceScenario::new(script, Default::default(), &Default::default())
        .err()
        .unwrap();
    assert!(
        errors.iter().any(|e| e
            .message
            .contains("Zankou Kindling must be integral in0..1.")),
        "{:?}",
        errors
    );

    let non_zankou = "options duration=1 crit=fixed;
        mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1 start_kindling=0;
        target hp=1000 def=0 resist%=0; active mint;";
    let errors = PreparedSourceScenario::new(non_zankou, Default::default(), &Default::default())
        .err()
        .unwrap();
    assert!(
        errors.iter().any(|e| e
            .message
            .contains("start_kindling is only supported by Zankou.")),
        "{:?}",
        errors
    );
}

#[test]
fn source_rejects_retired_team_fons_query() {
    let source = "options duration=1 crit=fixed;
        mint char lvl=80/80 awakening=0 talent=1,1,1 qte=1;
        target hp=1000 def=0 resist%=0; active mint;
        if .team.fons!=0 {let assertion_failure=1/0;}";
    let result = PreparedSourceScenario::new(source, Default::default(), &Default::default())
        .unwrap()
        .run(42)
        .unwrap();
    assert!(!result.report.success);
    let diagnostic = result.diagnostic.unwrap();
    assert!(diagnostic.message.contains(".team.fons"), "{diagnostic:?}");
    assert_eq!(diagnostic.loc.line, 4);
}
