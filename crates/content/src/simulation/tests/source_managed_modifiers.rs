use crate::simulation::tests::support::run_source as run;

#[test]
fn replay_effect_observations_keep_owner_expiry_context_without_managed_buffs() {
    use crate::simulation::ExactFraction as F;
    use ntesim_core::kernel::timing::ClockDomain;
    for (owner, awakening, id, key, amount) in [
        (
            "nanally",
            "[]",
            "nanally.authority",
            "crit_damage_bonus",
            F::new(3, 10).unwrap(),
        ),
        (
            "aurelia",
            "[1]",
            "aurelia.a1_cadenza",
            "crit_rate_bonus",
            F::new(3, 20).unwrap(),
        ),
    ] {
        let result = run(&format!(
            "options duration=25 crit=fixed;
            {owner} char lvl=80/80 awakening={awakening} talent=8;
            target hp=1000000000 def=1080 resist%=0.2;
            active {owner}; {owner} skill; {owner} attack; wait(25);"
        ));
        assert!(result.report.success && result.report.execution_completed);
        let effects = result
            .report
            .state_timeline
            .iter()
            .flat_map(|frame| &frame.inspection)
            .flat_map(|entry| &entry.effects)
            .filter(|effect| effect.id == id)
            .collect::<Vec<_>>();
        assert!(!effects.is_empty(), "{owner}");
        let deadline = effects[0].expires_at_us.unwrap();
        assert!(deadline > 10_000_000 && deadline < 15_000_000);
        for effect in effects {
            assert_eq!(effect.modifiers[key], amount);
            assert_eq!(effect.clock_basis, ClockDomain::World);
            assert_eq!(effect.expires_at_us, Some(deadline));
            assert_eq!(effect.buff_instance_id, None);
        }
        assert!(!result.report.buff_catalog.iter().any(|buff| buff.id == id));
        assert!(
            result
                .report
                .state_timeline
                .last()
                .unwrap()
                .inspection
                .iter()
                .flat_map(|entry| &entry.effects)
                .all(|effect| effect.id != id)
        );
        super::assert_native_replay(&result);
    }
}

#[test]
fn replay_effect_observations_supplement_marks_without_universal_damage_modifiers() {
    use crate::simulation::{ExactFraction as F, GameEffectCondition};
    let result = run("options duration=12 crit=fixed;
        chaos char lvl=80/80 awakening=[2,5] talent=8;
        target hp=1000000000 def=1080 resist%=0.2;
        active chaos; chaos skill; chaos attack; wait(12);");
    assert!(result.report.success && result.report.execution_completed);
    let observed = result
        .report
        .state_timeline
        .iter()
        .flat_map(|frame| &frame.inspection)
        .find(|entry| {
            entry
                .effects
                .iter()
                .any(|effect| effect.id == "chaos.warrant")
        })
        .unwrap();
    assert_eq!(observed.damage_bonus, F::new(0, 1).unwrap());
    let effect = observed
        .effects
        .iter()
        .find(|effect| effect.id == "chaos.warrant")
        .unwrap();
    assert_eq!(effect.modifiers["damage_bonus"], F::new(1, 2).unwrap());
    assert_eq!(effect.modifiers["defense_ignore"], F::new(1, 5).unwrap());
    assert_eq!(effect.condition, Some(GameEffectCondition::WarrantSingle));
    let instance = effect.buff_instance_id.unwrap();
    assert!(result.report.state_timeline.iter().any(|frame| {
        frame
            .buff_diff
            .as_ref()
            .is_some_and(|diff| diff.upsert.iter().any(|buff| buff.instance_id == instance))
    }));
    assert!(
        result
            .report
            .buff_catalog
            .iter()
            .filter(|buff| buff.id == "chaos.warrant")
            .all(|buff| !buff.stat_modifiers.contains_key("damage_bonus")
                && !buff.stat_modifiers.contains_key("defense_ignore"))
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_zero_support_atk_follows_two_native_entries_and_off_field_expiry() {
    let result = run("options stop=victory crit=random;
        zero char lvl=80/80 awakening=5 talent=1;
        mint char lvl=80/80 awakening=0 talent=1 start_cycle=100;
        nanally char lvl=80/80 awakening=0 talent=1 start_cycle=100;
        target hp=100000000 def=0 resist%=0; active mint;
        if .zero.mods.support_atk || .zero.support_atk.active {let assertion_failure=1/0;}
        for let i=0; i<2; i=i+1 {
            wait_until(i*25);
            if i==1 {nanally swap;}
            zero swap;
            if !.zero.support_atk.active || .zero.mods.support_atk!=i*25+20-.time {let assertion_failure=1/0;}
            mint swap;
            if .zero.onfield || .zero.mods.support_atk!=i*25+20-.time {let assertion_failure=1/0;}
            wait_until(i*25+20-0.000001);
            if .zero.mods.support_atk!=0.000001 {let assertion_failure=1/0;}
            wait(0.000001);
            if .zero.support_atk.active || .zero.mods.support_atk {let assertion_failure=1/0;}
        }");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    assert_eq!(
        result
            .report
            .trace
            .iter()
            .filter(|event| event.event_kind == "zero_a5_atk_buff")
            .count(),
        2
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_zero_support_buff_has_no_living_carrier_after_owner_defeat() {
    let result = run("options stop=victory crit=random;
        zero char lvl=80/80 awakening=5 talent=1;
        mint char lvl=80/80 awakening=0 talent=1 start_cycle=100;
        target hp=100000000 def=0 resist%=0; active mint;
        incoming zero at=4 damage=100000000;
        zero swap; mint swap;
        if !.zero.support_atk.active {let assertion_failure=1/0;}
        wait_until(4);
        if .zero.hp || .zero.support_atk.active || .zero.mods.support_atk {let assertion_failure=1/0;}");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_mint_managed_buffs_keep_independent_reaction_refresh_and_skill_deadlines() {
    let result = run("options stop=victory crit=random;
        mint char lvl=80/80 awakening=5 talent=1 start_cycle=100;
        zero char lvl=80/80 awakening=0 talent=1 start_cycle=100;
        target hp=100000000 def=0 resist%=0; active mint;
        if .mint.attendance.active || .mint.crit_damage.active {let assertion_failure=1/0;}
        mint skill;
        if !.mint.crit_damage.active || .mint.mods.crit_damage!=6.199568-.time {let assertion_failure=1/0;}
        let leave=.time;
        zero swap;
        if !.mint.attendance.active || .mint.mods.attendance!=leave+15.633333-.time {let assertion_failure=1/0;}
        let enter=.time;
        mint swap;
        if .mint.mods.attendance!=enter+15.739424-.time {let assertion_failure=1/0;}
        wait_until(6.199567);
        if !.mint.crit_damage.active || .mint.mods.crit_damage!=0.000001 {let assertion_failure=1/0;}
        wait(0.000001);
        if .mint.crit_damage.active || .mint.mods.crit_damage {let assertion_failure=1/0;}
        wait(.mint.skill.cd);
        let next=.time;
        mint skill;
        if !.mint.crit_damage.active || .mint.mods.crit_damage!=next+6.199568-.time {let assertion_failure=1/0;}
        wait_until(next+6.199568);
        if .mint.crit_damage.active || .mint.mods.crit_damage || !.mint.attendance.active {let assertion_failure=1/0;}
        wait_until(enter+15.739424);
        if .mint.attendance.active || .mint.mods.attendance {let assertion_failure=1/0;}");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    assert_eq!(
        result
            .report
            .trace
            .iter()
            .filter(|event| event.event_kind == "mint_a3_attendance_bonus_applied")
            .count(),
        2
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_sakiri_team_atk_reads_the_actual_carrier_across_two_paid_bursts() {
    let result = run("options stop=victory crit=random;
        sakiri char lvl=80/80 awakening=4 talent=1 start_energy=120;
        sakiri add stats ce%=3;
        mint char lvl=80/80 awakening=0 talent=1;
        target hp=100000000 def=0 resist%=0; active sakiri;
        if .sakiri.mods.team_atk || .sakiri.team_atk.active {let assertion_failure=1/0;}
        repeat 2 {
            let start=.time;
            sakiri burst;
            if !.sakiri.team_atk.active || .sakiri.mods.team_atk!=start+20-.time {let assertion_failure=1/0;}
            mint swap;
            if .sakiri.onfield || .sakiri.mods.team_atk!=start+20-.time {let assertion_failure=1/0;}
            while .time<start+20 {wait(start+20-.time);}
            if .sakiri.team_atk.active || .sakiri.mods.team_atk {let assertion_failure=1/0;}
            sakiri swap;
            repeat 3 {sakiri attack:5;}
        }");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    assert_eq!(result.report.final_actor_states[0].spent_energy, 240);
    super::assert_native_replay(&result);
}

#[test]
fn source_sakiri_team_atk_obeys_native_snapshot_and_living_recipient_lifetimes() {
    for (victim, expected) in [("sakiri", true), ("mint", false)] {
        let result = run(&format!(
            "options stop=victory crit=random;
            sakiri char lvl=80/80 awakening=4 talent=1 start_energy=120;
            mint char lvl=80/80 awakening=0 talent=1;
            target hp=100000000 def=0 resist%=0; active sakiri;
            incoming {victim} at=4 damage=100000000;
            sakiri burst;
            while .time<4 {{wait(4-.time);}}
            if .sakiri.team_atk.active!={} {{let assertion_failure=1/0;}}
            if .sakiri.mods.team_atk!={} {{let assertion_failure=1/0;}}
            while .time<20 {{wait(20-.time);}}
            if .sakiri.team_atk.active || .sakiri.mods.team_atk {{let assertion_failure=1/0;}}",
            u8::from(expected),
            if expected { 16 } else { 0 }
        ));
        assert!(
            result.report.success && result.report.execution_completed,
            "{victim}: {:?}; {:?}",
            result.diagnostic,
            result.report.halt_diagnostic
        );
        super::assert_native_replay(&result);
    }
    let alone = run("options stop=victory crit=random;
        sakiri char lvl=80/80 awakening=4 talent=1 start_energy=120;
        target hp=100000000 def=0 resist%=0; active sakiri;
        sakiri burst;
        if .sakiri.team_atk.active || .sakiri.mods.team_atk {let assertion_failure=1/0;}");
    assert!(alone.report.execution_completed, "{:?}", alone.diagnostic);
}

#[test]
fn source_sakiri_defeat_bonus_reads_the_native_independent_deadline() {
    let result = run("options stop=victory crit=random;
        sakiri char lvl=80/80 awakening=3 talent=1;
        target hp=1 def=0 resist%=0;
        target hp=100000000 def=0 resist%=0; active sakiri;
        if .sakiri.mods.defeat_bonus || .sakiri.defeat_bonus.active {let assertion_failure=1/0;}
        sakiri skill;
        if !.sakiri.defeat_bonus.active || .sakiri.mods.defeat_bonus!=15.464215-.time {let assertion_failure=1/0;}
        wait_until(15.464215);
        if .sakiri.mods.defeat_bonus || .sakiri.defeat_bonus.active {let assertion_failure=1/0;}");
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}; {:?}",
        result.diagnostic,
        result.report.halt_diagnostic
    );
    super::assert_native_replay(&result);
}

#[test]
fn source_managed_modifiers_distinguish_absence_from_unknown_owner_names() {
    for owner in ["zero", "sakiri"] {
        let prefix = format!(
            "options stop=victory crit=random;
            {owner} char lvl=80/80 awakening=0 talent=1;
            target hp=100000000 def=0 resist%=0; active {owner};"
        );
        let known = if owner == "zero" {
            "support_atk"
        } else {
            "team_atk"
        };
        assert!(
            run(&format!(
                "{prefix} if .{owner}.mods.{known} {{let assertion_failure=1/0;}}"
            ))
            .report
            .execution_completed
        );
        for (field, error) in [
            ("mods.unknown", "Unknown timed modifier"),
            ("unknown.active", "Unknown state"),
        ] {
            let result = run(&format!("{prefix} wait(.{owner}.{field});"));
            let diagnostic = result.diagnostic.unwrap();
            assert!(diagnostic.message.contains(error), "{diagnostic:?}");
            assert!(diagnostic.loc.length > 0);
            assert!(!result.report.execution_completed);
        }
    }
}
