use super::*;

fn program(source: &str) -> PreparedSourceScenario {
    PreparedSourceScenario::new(source, Default::default(), &ExecutionLimits::default()).unwrap()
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
