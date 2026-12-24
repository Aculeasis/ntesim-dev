use super::{validation::*, *};

#[test]
fn duplicate_fields_are_rejected_in_every_configuration_and_action_scope() {
    for source in [
        "options duration=1 duration=2;",
        "mint char lvl=80/80 lvl=1/20;",
        "mint char awakening=0 awakening=[1];",
        "mint char talent=1 talent=2;",
        "mint char start_energy=1 +params=[start_energy=2];",
        "mint add weapon=example refine=1 refine=2;",
        "mint add weapon=example lvl=80/80 lvl=1/20;",
        "mint add stats atk%=0.1 atk%=0.2;",
        "target hp=100 hp=200;",
        "hurt every interval=1 interval=2;",
        "incoming mint damage=1 damage=2;",
        "mint dash[critical=true,critical=false];",
    ] {
        let diagnostics = validate_frontend(source);
        assert_eq!(diagnostics.len(), 1, "{source}: {diagnostics:?}");
        assert_eq!(diagnostics[0].code, DiagnosticCode::Syntax, "{source}");
        assert!(
            diagnostics[0].message.contains("duplicate field"),
            "{source}"
        );
    }
}

#[test]
fn duplicate_ranges_point_to_the_second_key_in_utf16_source() {
    let source = "# 😀\r\noptions duration=1 duration=2;";
    let diagnostics = validate_frontend(source);
    assert_eq!(
        diagnostics[0].loc,
        SourceLocation {
            line: 2,
            column: 20,
            offset: 25,
            length: 8
        }
    );
    let json = serde_json::to_string(&diagnostics).unwrap();
    assert_eq!(
        serde_json::from_str::<Vec<Diagnostic>>(&json).unwrap(),
        diagnostics
    );
}

#[test]
fn declarations_require_preceding_owners_but_stats_rows_still_sum() {
    let diagnostics = validate_frontend(
        "mint add stats atk=1; mint char; active mint; mint add stats atk=2; mint add stats atk=3;",
    );
    assert_eq!(diagnostics.len(), 1);
    assert!(diagnostics[0].message.contains("before using"));
    let diagnostics = validate_frontend(
        "mint char; mint char; mint add weapon=x; mint add weapon=y; active mint; active mint;",
    );
    assert_eq!(diagnostics.len(), 3);
}

#[test]
fn action_owner_validation_descends_into_all_control_flow_branches() {
    let source = "mint char; active mint; if 1 { missing attack; } else { repeat 2 { absent skill; } } while 0 { other burst; } for let i=0; i<1; i=i+1 { unknown dash; } for i in 0..0 { invalid swap; }";
    let diagnostics = validate_frontend(source);
    assert_eq!(diagnostics.len(), 5, "{diagnostics:?}");
    assert!(
        diagnostics
            .iter()
            .all(|d| d.message.contains("Unknown action character"))
    );
    assert!(
        diagnostics
            .windows(2)
            .all(|d| d[0].loc.offset < d[1].loc.offset)
    );
}

#[test]
fn awakening_selection_checks_identity_and_preserves_nonprefix_sets() {
    for selection in ["7", "[0]", "[7]", "[1,1]"] {
        assert_eq!(
            validate_frontend(&format!("mint char awakening={selection};")).len(),
            1
        );
    }
    for selection in ["0", "6", "[]", "[6,2]"] {
        assert!(validate_frontend(&format!("mint char awakening={selection};")).is_empty());
    }
}

#[test]
fn all_public_presets_pass_frontend_binding_validation() {
    for source in super::tests::PRESET_EXAMPLES {
        let diagnostics = validate_frontend(source);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
    }
}

#[test]
fn lexical_scopes_reject_forward_references_and_constant_assignment() {
    for (source, message) in [
        ("let x=y; let y=1;", "Unknown variable 'y'"),
        ("let x=x;", "Unknown variable 'x'"),
        ("const n=1; n=2;", "Cannot assign constant 'n'"),
        ("let n=1; let n=2;", "Duplicate or reserved variable 'n'"),
        (
            "if 1 { let local=2; } wait(local);",
            "Unknown variable 'local'",
        ),
        (
            "for let i=0; i<2; i=i+1 {} wait(i);",
            "Unknown variable 'i'",
        ),
        ("for let i=0; i<2; j=i+1 {}", "Unknown variable 'j'"),
        ("for i in 0..2 {} wait(i);", "Unknown variable 'i'"),
        ("for i in 0..i {}", "Unknown variable 'i'"),
        ("for i in 0..2 { i=5; }", "Cannot assign constant 'i'"),
        ("let trials=1;", "Duplicate or reserved variable 'trials'"),
        ("break;", "Loop control requires"),
        ("continue;", "Loop control requires"),
        ("custom(1);", "Unknown built-in 'custom'"),
    ] {
        let diagnostics = validate_frontend(source);
        assert_eq!(diagnostics.len(), 1, "{source}: {diagnostics:?}");
        assert!(
            diagnostics[0].message.contains(message),
            "{source}: {diagnostics:?}"
        );
    }
    assert!(
        validate_frontend(
            "const n=2; if 1 { let n=3; n=4; } repeat n { continue; } while 1 { break; }
             for char in 0..n { wait(char); } for let in=0; in<n; in=in+1 { wait(in); }"
        )
        .is_empty()
    );
}

#[test]
fn configuration_constants_follow_authored_order_not_ast_storage_order() {
    assert!(
        validate_frontend("const n=2; mint char talent=n,n+1,n+2,n+1; active mint; wait(n);")
            .is_empty()
    );
    let diagnostics = validate_frontend("mint char talent=1,1,1,n; const n=2; active mint;");
    assert_eq!(diagnostics.len(), 1);
    assert!(diagnostics[0].message.contains("Unknown variable 'n'"));
}

#[test]
fn editor_diagnostics_point_to_the_authored_token_across_line_endings() {
    for (script, token, message) in [
        ("hurt often\namount=1;", "often", "expected 'every'"),
        (
            "mint char talent=1 +param=[test=1];",
            "param",
            "expected 'params'",
        ),
        ("mint add typo=x;", "typo", "unknown add type"),
        (
            "mint add cartridge=x amount=1;",
            "amount",
            "expected 'count'",
        ),
        ("mint char; active ghost;", "ghost", "Declare 'ghost char"),
        ("incoming ghost damage=1;", "ghost", "Declare 'ghost char"),
        ("combat ghost leaving=true;", "ghost", "Declare 'ghost char"),
        ("interrupt ghost at=1;", "ghost", "Declare 'ghost char"),
        ("set mint.res.energy=1;", "mint.res.energy", "cannot be set"),
        ("mint char awakening=[1,1];", "[1,1]", "Awakening requires"),
        ("let n=1; let n=2;", "n", "Duplicate or reserved"),
        (
            "for let i=0; i<1; missing=i+1 {}",
            "missing",
            "Unknown variable",
        ),
        ("for trials in 0..1 {}", "trials", "Duplicate or reserved"),
        (
            "for let trials=0; 0; i=1 {}",
            "trials",
            "Duplicate or reserved",
        ),
        ("target resist%=0 resist%=1;", "resist%", "duplicate field"),
        (
            "options duration=1; options seed=2;",
            "options",
            "only once",
        ),
        ("wait(1 2);\n@", "2", "expected"),
        ("wait(12msx);", "12msx", "12msx"),
        ("wait(1.2.3);", "1.2.3", "1.2.3"),
        ("wait(1abc);", "1abc", "1abc"),
    ] {
        let source = format!("# 😀\r\n// ⚡\r{script}");
        let errors = validate_frontend(&source);
        let error = &errors[0];
        let offset = source[..source.rfind(token).unwrap()]
            .encode_utf16()
            .count();
        assert_eq!(error.loc.line, 3, "{script}: {error:?}");
        assert_eq!(error.loc.offset, offset, "{script}: {error:?}");
        assert_eq!(error.loc.length, token.len(), "{script}: {error:?}");
        assert!(error.message.contains(message), "{script}: {error:?}");
    }
}

#[test]
fn missing_terminators_point_to_the_insertion_before_the_next_statement() {
    for first in [
        "options duration=5",
        "target hp=20 def=0 resist%=0",
        "mint char lvl=80/80",
        "wait(1)",
    ] {
        let source = format!("{first} # note\r\nactive mint;");
        let error = &validate_frontend(&source)[0];
        assert_eq!(
            error.loc,
            SourceLocation {
                line: 1,
                column: first.len() + 1,
                offset: first.len(),
                length: 0
            }
        );
        assert!(error.message.contains("';'"));
    }
    assert!(parse_nte("options duration=1\r\n seed=2; mint char\n lvl=80/80;").is_ok());
}

#[test]
fn keywords_as_variable_names_do_not_start_declarations_or_control_flow() {
    for name in [
        "active",
        "dummy",
        "incoming",
        "hurt",
        "options",
        "combat",
        "interrupt",
        "char",
        "add",
        "repeat",
        "if",
    ] {
        let source = format!("let {name}=1; {name}=2; if {name} {{ wait({name}); }}");
        assert!(validate_frontend(&source).is_empty(), "{source}");
    }
}
