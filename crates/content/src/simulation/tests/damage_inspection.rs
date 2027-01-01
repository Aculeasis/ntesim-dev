use super::*;

fn program(source: &str) -> PreparedSourceScenario {
    PreparedSourceScenario::new(source, Default::default(), &ExecutionLimits::default()).unwrap()
}

#[test]
fn damage_inspection_matches_permanent_defense_ignore_by_awakening() {
    use ntesim_core::buffs::dispatch::BuffRecipient;
    for (actor, nodes, expected) in [
        ("shinku", "[6]", &[][..]),
        ("shinku", "[1]", &[("shinku.a1", 12)]),
        ("shinku", "6", &[("shinku.a1", 12), ("shinku.r6", 15)]),
        ("daffodil", "[6]", &[("daffodil.a6", 15)]),
        ("lacrimosa", "[6]", &[]),
        ("lacrimosa", "6", &[("lacrimosa.r6", 20)]),
    ] {
        // Stop after the first Normal, before Lacrimosa's Nightmare ticks.
        let source = program(&format!(
            "options duration=0.3 crit=fixed;
             {actor} char lvl=80/80 awakening={nodes} talent=8;
             target hp=1000000000 def=1080 resist%=0.2 boss=true;
             active {actor}; {actor} attack; wait(1);"
        ));
        let report = source.run_sample(42).unwrap().report;
        assert!(report.success && report.execution_completed);
        let mut total = ExactFraction::default();
        let effects = &report.state_timeline[0].inspection[0].effects;
        let mut observed = effects
            .iter()
            .filter(|e| e.modifiers.contains_key("defense_ignore"));
        for &(id, percent) in expected {
            let effect = observed.next().unwrap();
            assert_eq!(effect.id, id);
            assert_eq!(effect.recipient, BuffRecipient::SelfActor);
            assert_eq!(effect.expires_at_us, None);
            let value = effect.modifiers["defense_ignore"];
            assert_eq!(value, ExactFraction::new(percent, 100).unwrap());
            total = total.add(value).unwrap();
        }
        assert!(observed.next().is_none());
        let inspected = source.inspect_damage(42).unwrap();
        assert_eq!(
            inspected.hits[0]
                .calculation
                .as_ref()
                .unwrap()
                .defense_ignore,
            total
        );
    }
}

#[test]
fn damage_inspection_tracks_effective_ratios_and_actual_crits_across_breaks() {
    let source = program(
        "options stop=victory seed=42 crit=random;
         blackbird char lvl=80/80 awakening=[2] talent=8;
         blackbird add stats dmg%=0.1 cr%=0.4 attack_dmg%=0.2 skill_dmg%=0.3 summon_dmg%=0.15;
         target hp=1000000000 def=1080 resist%=0.2 break_gauge=1 max_break_gauge=1 broken_duration=1 discord_fraction%=0.1;
         active blackbird; blackbird skill; blackbird attack;",
    );
    let sample = source.run_sample(42).unwrap().report;
    let inspected = source.inspect_damage(42).unwrap();
    assert_eq!(sample.hit_receipts.len(), inspected.hits.len());
    assert_eq!(sample.total_damage_exact, inspected.total_damage_exact);
    let first = inspected.hits[0].calculation.as_ref().unwrap();
    // Blackbird A2 doubles the 171.4% primary coefficient only.
    assert_eq!(first.ratio, ExactFraction::new(857, 250).unwrap());
    assert_eq!(
        first.defense_factor,
        Some(ExactFraction::new(1, 2).unwrap())
    );
    assert_eq!(
        first.resistance_factor,
        Some(ExactFraction::new(4, 5).unwrap())
    );
    let one = ExactFraction::new(1, 1).unwrap();
    let mut saw_break = false;
    for (receipt, hit) in sample.hit_receipts.iter().zip(&inspected.hits) {
        assert_eq!(receipt.time_us, hit.time_us);
        assert_eq!(receipt.critical, hit.critical);
        assert_eq!(receipt.damage, hit.damage);
        assert_eq!(receipt.rounded_damage, hit.rounded_damage);
        if receipt.break_contribution.is_some() {
            assert!(hit.calculation.is_none());
            saw_break = true;
            continue;
        }
        let direct = hit.calculation.as_ref().unwrap();
        let bonus = direct.bonus.as_ref().unwrap();
        let sum = [
            receipt.static_general_damage_bonus,
            receipt.static_element_damage_bonus,
            receipt.static_mental_damage_bonus,
            bonus.authored,
            bonus.team,
            bonus.character,
            bonus.equipment,
            bonus.reaction,
            bonus.buffs,
        ]
        .into_iter()
        .try_fold(ExactFraction::new(0, 1).unwrap(), ExactFraction::add)
        .unwrap();
        assert_eq!(sum, bonus.total);
        let reconstructed = [
            direct.ratio,
            one.add(sum).unwrap(),
            direct.crit_factor,
            direct.defense_factor.unwrap_or(one),
            direct.resistance_factor.unwrap_or(one),
            direct.final_multiplier,
            direct.special_multiplier,
        ]
        .into_iter()
        .try_fold(direct.stat, ExactFraction::mul)
        .unwrap();
        assert_eq!(reconstructed, receipt.damage);
    }
    assert!(saw_break);
}

#[test]
fn damage_inspection_does_not_scale_replacement_bases_twice() {
    let source = program(
        "options stop=victory;
         chiz char lvl=80/80 awakening=[] talent=8;
         target hp=100000000 def=1080 resist%=0;
         active chiz; chiz skill[hold=10s];",
    );
    let inspected = source.inspect_damage(42).unwrap();
    let coin = inspected
        .hits
        .iter()
        .filter_map(|h| h.calculation.as_ref())
        .find(|c| c.replacement_base)
        .unwrap();
    assert_eq!(coin.stat, ExactFraction::new(2811, 1).unwrap());
    assert_eq!(coin.ratio, ExactFraction::new(1, 1).unwrap());
}

#[test]
fn damage_inspection_attributes_personal_target_bonuses_and_their_clocks() {
    use GameEffectCondition::Against;
    use GameTargetReason::*;
    use ntesim_core::kernel::timing::ClockDomain::{ObjectLifetime, World};

    let kite = include_str!("../../../../../examples/kite-marked-cycles.nte").replace(
        "skia char lvl=80/80 awakening=0",
        "skia char lvl=80/80 awakening=[3]",
    );
    let two = kite.replace(
        "target hp=",
        "mint char lvl=80/80 awakening=[6] talent=1;
        target hp=21000 def=0 resist%=0; target hp=",
    );
    let boxing = two
        .replace(
            "mint char",
            "nanally char lvl=80/80 awakening=0 talent=1;
        nanally add weapon=fork_boxingcandy refine=1; mint char",
        )
        .replace(
            "zero char lvl=80/80 awakening=0 talent=1 start_cycle=100;",
            "",
        )
        .replace("zero swap", "nanally swap");
    let whale = include_str!("../../../../../examples/whale-break-defeat-cycles.nte")
        .replace("awakening=0", "awakening=[3]");
    let pact = "options duration=35 crit=fixed; jiuyuan char lvl=80/80 awakening=[5] talent=8;
        target hp=1000000000 def=1080 resist%=0.2; active jiuyuan; jiuyuan skill; wait(60);";
    let sakiri = include_str!("../../../../../examples/sakiri-suppression-cycles.nte").replacen(
        "awakening=0",
        "awakening=6",
        1,
    );
    let fang = |marked| FangThrust {
        marked,
        single_damage_bonus: ExactFraction::new(8, 100).unwrap(),
    };
    for (script, slot, target_index, reason, key, percent, clock) in [
        (kite.as_str(), 1, 0, fang(1), "damage_bonus", 8, Some(World)),
        (&two, 1, 1, fang(2), "damage_bonus", 4, Some(World)),
        (&two, 1, 0, Remora, "damage_bonus:LAKSHANA", 10, Some(World)),
        (&two, 1, 0, Stain, "damage_bonus:LAKSHANA", 10, Some(World)),
        (&two, 3, 0, AtMostFortyPercentHp, "damage_bonus", 15, None),
        (&boxing, 2, 0, BelowHalfHp, "damage_bonus", 28, None),
        (&boxing, 2, 1, AtLeastHalfHp, "damage_bonus", 22, None),
        (&whale, 0, 0, NonBoss, "damage_bonus", 15, None),
        (&whale, 0, 0, Broken, "damage_bonus", 12, Some(World)),
        (pact, 0, 0, RosePact, "damage_bonus", 8, Some(World)),
        (&sakiri, 0, 0, Debuff(3), "damage_bonus", 3, Some(World)),
        (
            include_str!("../../../../../examples/tiger-tally-cycles.nte"),
            0,
            0,
            TalismanBoss,
            "damage_bonus",
            10,
            Some(World),
        ),
        (
            include_str!("../../../../../examples/film-break-cycles.nte"),
            0,
            0,
            Broken,
            "damage_bonus",
            10,
            Some(World),
        ),
        (
            include_str!("../../../../../examples/officer-whisker-cycles.nte"),
            0,
            1,
            Boss,
            "damage_bonus",
            15,
            None,
        ),
        (
            include_str!("../../../../../examples/black-tome-cycles.nte"),
            0,
            0,
            Linked,
            "damage_bonus:CHAOS",
            20,
            Some(ObjectLifetime),
        ),
    ] {
        let report = program(script).run_sample(42).unwrap().report;
        assert!(report.success && report.execution_completed, "{reason:?}");
        let mut found = false;
        for entry in report
            .state_timeline
            .iter()
            .flat_map(|frame| &frame.inspection)
        {
            for effect in &entry.effects {
                if effect.condition
                    != Some(Against {
                        target_index,
                        reason,
                    })
                {
                    continue;
                }
                assert_eq!(entry.slot, slot, "{reason:?}");
                assert_eq!(
                    effect.modifiers[key],
                    ExactFraction::new(percent, 100).unwrap(),
                    "{reason:?}"
                );
                assert_eq!(effect.expires_at_us.map(|_| effect.clock_basis), clock);
                assert_eq!(
                    effect.buff_instance_id.is_some(),
                    matches!(reason, Remora | Stain)
                );
                found = true;
            }
        }
        assert!(found, "{reason:?}");
    }
}
