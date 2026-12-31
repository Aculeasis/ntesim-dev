use super::{compiler::SourceRequest, source::compile_response};

const PREFIX: &str = "options duration=20; mint char lvl=80/80 awakening=0 talent=1; target hp=100000000 def=0 resist%=0; active mint;";

#[test]
fn native_compilation_retains_live_source_without_running_or_unrolling_loops() {
    for rotation in [
        "while .time<10 {mint attack; wait_for_energy(1);}",
        "mint attack; delay(20.125ms); mint attack;",
        "while 1 {}",
    ] {
        let source = format!("{PREFIX}{rotation}");
        let response = compile_response(&SourceRequest {
            source: source.clone(),
            limits: Default::default(),
        });
        assert!(
            response.diagnostics.is_empty(),
            "{:?}",
            response.diagnostics
        );
        let compiled = response.compiled.unwrap();
        assert_eq!(compiled.input.source, source);
        assert!(compiled.request.actions.is_empty());
        assert_eq!(
            response.party.unwrap().actors[0].character_id,
            compiled.request.actors[0].character_id
        );
        let options = response.options.unwrap();
        assert_eq!(options.trials, compiled.trials);
        assert_eq!(options.relative_duration_us, 20_000_000);
    }
}

#[test]
fn closed_invalid_waits_and_counts_keep_valid_party_and_exact_expression_ranges() {
    for rotation in [
        "wait(-1);",
        "wait();",
        "wait_for_energy(1/2);",
        "delay(-1ms);",
        "delay(0.1us);",
        "delay();",
        "repeat (1-0.0000000000000000001) {}",
        "for i in 0..(3/2) {}",
        "for i in -9007199254740992..0 {}",
    ] {
        let response = compile_response(&SourceRequest {
            source: format!("# 🦀\r\n{PREFIX}\r\n{rotation}"),
            limits: Default::default(),
        });
        assert!(response.compiled.is_none());
        assert!(response.party.is_some());
        assert_eq!(response.options.unwrap().seed, 42);
        assert_eq!(response.diagnostics[0].loc.line, 3);
        assert!(response.diagnostics[0].loc.offset > PREFIX.len());
        assert!(response.diagnostics[0].loc.length > 0);
    }
    let response = compile_response(&SourceRequest {
        source: PREFIX.replace("hp=100000000", "hp=-1"),
        limits: Default::default(),
    });
    assert!(response.compiled.is_none() && response.party.is_none() && response.options.is_none());
}

#[test]
fn source_rejects_legacy_setters_and_read_only_destinations() {
    for rotation in [
        "set_menacing_gaze(8);",
        "set_cycle_energy(mint, 100);",
        "target t0 break;",
        "target t0 break_gauge=0;",
        "set mint.resources.cycle = 100;",
        "set mint.res.menacing_gaze = 8;",
        "set mint.res.energy = 100;",
    ] {
        let response = compile_response(&SourceRequest {
            source: format!("{PREFIX}{rotation}"),
            limits: Default::default(),
        });
        assert!(response.compiled.is_none(), "{rotation}");
        assert!(!response.diagnostics.is_empty(), "{rotation}");
    }
}

#[test]
fn target_declarations_and_setters_keep_lexical_assignments_unambiguous() {
    let prefix = PREFIX.replace(
        "hp=100000000 def=0 resist%=0",
        "resist%=0 hp=100000000 def=0",
    );
    let response = compile_response(&SourceRequest {
        source: format!(
            "{prefix}let target=0; let set=0; target=1; set=target+1; set mint.res.cycle = set;"
        ),
        limits: Default::default(),
    });
    assert!(response.compiled.is_some(), "{:?}", response.diagnostics);
}

#[test]
fn native_scalar_preflight_respects_lexical_shadowing_and_for_scope() {
    let prefix = PREFIX.replacen(
        "options duration=20;",
        "options duration=20; const n=-1;",
        1,
    );
    let source = format!(
        "{prefix}repeat 1 {{let n=1; repeat 1 {{let n=2; wait(n);}} wait(n);}} for let n=0; n<1; n=n+1 {{wait(n);}} for n in 0..1 {{wait(n);}}"
    );
    let response = compile_response(&SourceRequest {
        source,
        limits: Default::default(),
    });
    assert!(
        response.diagnostics.is_empty(),
        "{:?}",
        response.diagnostics
    );
    for rotation in [
        "repeat 1 {let n=1; wait(n);} wait(n);",
        "if 1 {let n=1; wait(n);} else {wait(n);}",
        "repeat 1 {repeat 1 {wait(n);} let n=1;}",
    ] {
        let response = compile_response(&SourceRequest {
            source: format!("{prefix}{rotation}"),
            limits: Default::default(),
        });
        assert!(response.compiled.is_none() && response.party.is_some());
    }
}

#[test]
fn editor_distinguishes_invalid_keys_values_and_operators() {
    for (from, to, token) in [
        ("duration=20", "duration=20 typo=bad", "typo"),
        (
            "duration=20",
            "duration=20\n stamina_capacity=1",
            "stamina_capacity",
        ),
        ("duration=20", "duration=(1\n - 2)", "(1\n - 2)"),
        ("lvl=80/80", "lvl=100/80", "100/80"),
        ("talent=1", "talent=1 typo=\nunknown", "typo"),
        ("talent=1", "talent=1\nstart_energy=99999", "99999"),
        ("talent=1", "talent=1\nstart_hp=999999999", "999999999"),
        (
            "talent=1",
            "talent=1 start_hp=1\nstart_hp%=0.1",
            "start_hp%",
        ),
        ("target", "mint add stats typo%=\n1; target", "typo%"),
        ("target", "mint add stats atk=-100; target", "-100"),
        (
            "target",
            "mint add weapon=fork_mofeikesi refine=1; target",
            "fork_mofeikesi",
        ),
        (
            "target",
            "mint add weapon=fork_lingganzhongjiezhe refine=7; target",
            "7",
        ),
        (
            "target",
            "mint add weapon=fork_lingganzhongjiezhe refine=1 lvl=90/80; target",
            "90/80",
        ),
        (
            "target",
            "mint add weapon=fork_lingganzhongjiezhe refine=1 bogus=2; target",
            "bogus",
        ),
        (
            "target",
            "mint add cartridge=firefliesandtheforest count=6; target",
            "6",
        ),
        ("resist%=0", "resit%=\nbad", "resit%"),
        ("resist%=0", "resist%=0\nmax_hp=9", "9"),
        (
            "resist%=0",
            "resist%=0 break_gauge=2 broken_duration=0ms",
            "0ms",
        ),
        (
            "active mint;",
            "active mint; hurt every interval=1,\n-2 amount=1;",
            "-2",
        ),
        (
            "active mint;",
            "active mint; hurt every interval=1 amount=1,\n-3;",
            "-3",
        ),
        (
            "active mint;",
            "active mint; dummy t2 attack_start at=1 actor=mint;",
            "t2",
        ),
        ("active mint;", "active mint; dummy typo at=1;", "typo"),
        ("active mint;", "active mint; const n=true;", "true"),
        ("active mint;", "active mint; wait(min(1,-2));", "min(1,-2)"),
        ("active mint;", "active mint; wait(1/0);", "/"),
        ("active mint;", "active mint; mint attack[foo=bar];", "foo"),
        (
            "active mint;",
            "active mint; mint plunge[airtime=0ms,height_bonus%=0];",
            "0ms",
        ),
        (
            "active mint;",
            "active mint; mint plunge[airtime=1s,height_bonus%=3/2];",
            "3/2",
        ),
    ] {
        let source = format!("# 🦀\r\n{}", PREFIX.replace(from, to));
        let response = compile_response(&SourceRequest {
            source: source.clone(),
            limits: Default::default(),
        });
        let Some(error) = response.diagnostics.first() else {
            panic!("expected diagnostic for {source}")
        };
        let start = &source[..source.rfind(token).unwrap()];
        assert_eq!(
            error.loc.offset,
            start.encode_utf16().count(),
            "{source}: {error:?}"
        );
        assert_eq!(error.loc.length, token.len(), "{source}: {error:?}");
        assert_eq!(
            error.loc.line,
            start.split('\n').count(),
            "{source}: {error:?}"
        );
    }
}

#[test]
fn projected_crit_errors_point_to_each_owners_stat_and_keep_the_party_editable() {
    let source = "# 😀\r\n# Team\r\noptions iteration=1000 duration=120 seed=42 swap_delay=200ms puka=20 strict=true;
akane char lvl=80/80 awakening=[] talent=8;
akane add weapon=fork_prism refine=1 lvl=80/80;
akane add cartridge=streetboxer count=4;
elyms char lvl=80/80 awakening=[] talent=8;
elyms add weapon=fork_elyms refine=1 lvl=80/80;
akane add stats hp=5600 atk=420 cr%=0.8 cd%=1.2 dmg%=0.1 atk%=0.4;
elyms add cartridge=speedyhedgehog count=4;
elyms add stats cr%=0.69;
target hp=1000000000 def=0 resist%=0; active akane; wait(120);";
    let compile = |source: &str| {
        compile_response(&SourceRequest {
            source: source.into(),
            limits: Default::default(),
        })
    };
    let result = compile(source);
    assert!(result.compiled.is_none() && result.party.is_some() && result.options.is_some());
    assert_eq!(result.diagnostics.len(), 2, "{:?}", result.diagnostics);
    for (error, (actor, total, line, token)) in result.diagnostics.iter().zip([
        ("akane", "101.5%", 9, "0.8"),
        ("elyms", "100.5%", 11, "0.69"),
    ]) {
        assert!(
            error.message.contains(actor) && error.message.contains(total),
            "{error:?}"
        );
        assert!(!error.message.contains("denominator"));
        let prefix = &source[..source.find(token).unwrap()];
        assert_eq!(error.loc.line, line);
        assert_eq!(
            error.loc.column,
            prefix.rsplit('\n').next().unwrap().len() + 1
        );
        assert_eq!(error.loc.offset, prefix.encode_utf16().count());
        assert_eq!(error.loc.length, token.len());
    }
    let one = source.replace("cr%=0.8", "cr%=0.785");
    let remaining = compile(&one);
    assert_eq!(remaining.diagnostics.len(), 1);
    assert_eq!(remaining.diagnostics[0].loc.line, 11);
    for valid in [
        one.replace("cr%=0.69", "cr%=0.685"),
        source.replace("strict=true", "strict=false"),
        source.replace("strict=true", "strict=true crit=fixed"),
    ] {
        let response = compile(&valid);
        assert!(response.compiled.is_some(), "{:?}", response.diagnostics);
    }
}

#[test]
fn summed_crit_uses_the_last_contributing_expression_in_both_compilers() {
    for (value, message) in [("1/2+0.01", "100%"), ("1/4294967297", "denominator")] {
        let source = format!(
            "{PREFIX}\nmint add stats cr%=0.5;\nmint add stats cr%={value};\nmint add stats cr%=0; mint attack;"
        );
        let live = compile_response(&SourceRequest {
            source: source.clone(),
            limits: Default::default(),
        });
        let scheduled = super::compiler::validate_script(&source);
        assert_eq!(live.diagnostics, scheduled);
        let error = &live.diagnostics[0];
        assert!(error.message.contains(message), "{error:?}");
        assert_eq!(error.loc.offset, source.find(value).unwrap());
        assert_eq!(error.loc.length, value.len());
    }
}

#[test]
fn party_stats_errors_keep_exact_source_ranges_and_crit_policy() {
    for (declaration, token) in [
        ("party add stats typo%=1;", "typo%"),
        ("party add stats atk=-1;", "-1"),
        ("party add stats cr%=true;", "true"),
        (
            "party add stats hp=9007199254740992 atk=1;",
            "9007199254740992",
        ),
        ("party add stats cr%=future; const future=0.04;", "future"),
        ("party add stats cr%=0.01 cr%=0.02;", "cr%"),
        ("mint attack; party add stats cr%=0.04;", "party"),
        ("party char lvl=80/80 awakening=0 talent=8;", "char"),
        ("party add weapon=anything refine=1;", "weapon"),
    ] {
        let source = format!("{PREFIX}\n{declaration}");
        let response = compile_response(&SourceRequest {
            source: source.clone(),
            limits: Default::default(),
        });
        assert!(
            response.compiled.is_none() && response.party.is_none(),
            "{declaration}"
        );
        let error = &response.diagnostics[0];
        let expected = if declaration.contains("future") {
            source.find("future").unwrap()
        } else {
            source.rfind(token).unwrap()
        };
        assert_eq!(error.loc.offset, expected, "{declaration}: {error:?}");
        assert_eq!(error.loc.length, token.len(), "{declaration}: {error:?}");
    }
    let source = format!(
        "{PREFIX}
        mint add stats cr%=0.94;
        party add stats cr%=0.04;
        party add stats cr%=0; mint attack;"
    );
    let response = compile_response(&SourceRequest {
        source: source.clone(),
        limits: Default::default(),
    });
    assert!(response.compiled.is_none() && response.party.is_some());
    assert_eq!(
        response.diagnostics[0].loc.offset,
        source.find("0.04").unwrap()
    );
    assert_eq!(
        response.diagnostics,
        super::compiler::validate_script(&source)
    );
    for source in [
        source.replace("options ", "options strict=false "),
        source.replace("options ", "options crit=fixed "),
    ] {
        let response = compile_response(&SourceRequest {
            source,
            limits: Default::default(),
        });
        assert!(response.compiled.is_some(), "{:?}", response.diagnostics);
    }
}
