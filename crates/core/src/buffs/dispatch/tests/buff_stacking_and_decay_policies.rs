use super::*;

#[test]
fn buff_stacking_and_decay_policies() {
    let mut manager = BuffManager::default();

    let mut mods = BTreeMap::new();
    mods.insert(
        "dmg_bonus".to_string(),
        Ratio {
            numerator: 10,
            denominator: 100,
        },
    );

    let buff = BuffDefinition {
        stacking_scope: BuffStackingScope::PerSource,
        semantic_tags: Default::default(),
        source_lifetime: Default::default(),
        id: "warrior_stacks".to_string(),
        source: "passive".to_string(),
        recipient: BuffRecipient::SelfActor,
        duration_us: Some(2_000_000),
        refresh_policy: RefreshPolicy::Reset,
        max_stacks: 3,
        decay_policy: DecayPolicy::OneByOne,
        stat_modifiers: mods,
    };

    manager.apply_buff(buff.clone(), 0, 0).unwrap();
    assert!(manager.has_due_expiry(2_000_000));
    manager.apply_buff(buff.clone(), 0, 100_000).unwrap();
    assert!(!manager.has_due_expiry(2_000_000));
    manager.apply_buff(buff.clone(), 0, 200_000).unwrap();

    assert_eq!(manager.active_buffs[0].stacks, 3);
    assert!(!manager.has_due_expiry(2_199_999));
    assert!(manager.has_due_expiry(2_200_000));

    manager.advance_time(2_200_000);
    assert_eq!(manager.active_buffs[0].stacks, 2);

    manager.advance_time(4_200_000);
    assert_eq!(manager.active_buffs[0].stacks, 1);

    manager.advance_time(6_200_000);
    assert!(manager.active_buffs.is_empty());
    assert!(!manager.has_due_expiry(u64::MAX));
}

#[test]
fn simultaneous_reset_stacks_match_repeated_applications() {
    let mut definition = synthetic_buff(BuffStackingScope::Shared, RefreshPolicy::Reset);
    definition.max_stacks = 3;
    let mut grouped = BuffManager::default();
    let mut single = BuffManager::default();
    for (time, owner, count) in [(0, 0, 2), (3, 1, 5), (13, 1, 0), (14, 0, 1)] {
        grouped
            .apply_reset_stacks(definition.clone(), owner, time, count)
            .unwrap();
        for _ in 0..count {
            single.apply_buff(definition.clone(), owner, time).unwrap();
        }
        assert_eq!(grouped, single);
    }
    definition.decay_policy = DecayPolicy::OneByOne;
    assert!(grouped.apply_reset_stacks(definition, 0, 14, 2).is_err());
    assert_eq!(grouped, single);
}
