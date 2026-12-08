use super::*;

#[test]
fn recipient_queries_apply_source_lifetime_without_changing_snapshots() {
    let mut manager = BuffManager::default();
    let make = |id: &str, source_lifetime| BuffDefinition {
        stacking_scope: BuffStackingScope::PerSource,
        semantic_tags: Default::default(),
        source_lifetime,
        id: id.into(),
        source: id.into(),
        recipient: BuffRecipient::TeamAll,
        duration_us: None,
        refresh_policy: RefreshPolicy::Disallow,
        max_stacks: 1,
        decay_policy: DecayPolicy::AllAtOnce,
        stat_modifiers: BTreeMap::from([(
            "crit_damage_bonus_dot".into(),
            Ratio {
                numerator: 1,
                denominator: 2,
            },
        )]),
    };
    manager
        .apply_buff(make("continuous", BuffSourceLifetime::WhileAlive), 0, 0)
        .unwrap();
    manager
        .apply_buff(make("snapshot", BuffSourceLifetime::Snapshot), 1, 0)
        .unwrap();

    let living = std::collections::BTreeSet::from([0, 1]);
    assert_eq!(
        manager
            .get_stat_modifiers_for_actor_with_living_sources(2, 2, 0, &living)
            .unwrap()["crit_damage_bonus_dot"],
        Ratio {
            numerator: 1,
            denominator: 1
        }
    );
    let living = std::collections::BTreeSet::from([1]);
    assert_eq!(
        manager
            .get_stat_modifiers_for_actor_with_living_sources(2, 2, 0, &living)
            .unwrap()["crit_damage_bonus_dot"],
        Ratio {
            numerator: 1,
            denominator: 2
        }
    );
    assert_eq!(
        manager.get_stat_modifiers_for_actor(2, 2, 0),
        Err(DispatchError::MissingSourceLivenessContext)
    );
}

#[test]
fn cached_party_modifiers_follow_snapshots_and_stack_deadlines() {
    let mut manager = BuffManager::default();
    let ratio = |numerator, denominator| Ratio {
        numerator,
        denominator,
    };
    let buff = |value| BuffDefinition {
        id: "live_atk".into(),
        source: "support".into(),
        recipient: BuffRecipient::ActiveActor,
        stacking_scope: BuffStackingScope::PerSource,
        semantic_tags: Default::default(),
        source_lifetime: BuffSourceLifetime::WhileAlive,
        duration_us: Some(10),
        refresh_policy: RefreshPolicy::Reset,
        max_stacks: 2,
        decay_policy: DecayPolicy::OneByOne,
        stat_modifiers: BTreeMap::from([("atk_percent".into(), value)]),
    };
    let cached = |manager: &BuffManager, active, time| {
        manager
            .cached_party_actor_modifiers(0, active, time, 2)
            .unwrap()
            .and_then(|snapshot| {
                snapshot
                    .entries()
                    .iter()
                    .find_map(|(name, ratio)| (name == "atk_percent").then_some(*ratio))
            })
    };
    manager.apply_buff(buff(ratio(1, 2)), 1, 0).unwrap();
    assert_eq!(cached(&manager, 0, 0), Some(ratio(1, 2)));
    assert_eq!(cached(&manager, 0, 1), Some(ratio(1, 2)));
    assert_eq!(cached(&manager, 1, 1), None);
    assert!(
        manager
            .cached_party_actor_modifiers(0, 0, 1, 1)
            .unwrap()
            .unwrap()
            .entries()
            .is_empty()
    );

    let mut speculative = manager.clone();
    speculative.apply_buff(buff(ratio(1, 3)), 1, 3).unwrap();
    assert_eq!(cached(&speculative, 0, 3), Some(ratio(2, 3)));
    assert_eq!(cached(&manager, 0, 3), Some(ratio(1, 2)));
    speculative.apply_buff(buff(ratio(1, 3)), 1, 4).unwrap();

    assert!(
        manager
            .cached_party_actor_modifiers(0, 0, 10, 2)
            .unwrap()
            .is_none()
    );
    manager.advance_time(10);
    assert_eq!(cached(&manager, 0, 10), None);
    assert_eq!(cached(&speculative, 0, 13), Some(ratio(2, 3)));
    assert!(
        speculative
            .cached_party_actor_modifiers(0, 0, 14, 2)
            .unwrap()
            .is_none()
    );
    speculative.advance_time(14);
    assert_eq!(cached(&speculative, 0, 14), Some(ratio(1, 3)));
    assert_eq!(speculative.remove_owned_buff("live_atk", "support", 1), 1);
    assert_eq!(cached(&speculative, 0, 14), None);
}
