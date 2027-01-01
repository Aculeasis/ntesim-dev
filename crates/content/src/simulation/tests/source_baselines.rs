use crate::simulation::{GameActionCommand, PreparedSourceScenario, SourceTrialOutcome};

#[test]
fn source_curated_teams_and_historical_control_complete_relative_horizon() {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../presets/studio");
    let manifest: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../presets/studio/index.json")).unwrap();
    let mut failures = Vec::new();
    for entry in manifest["scripts"].as_array().unwrap() {
        if entry["selectable"] != true && entry["id"] != "s5" {
            continue;
        }
        let source =
            std::fs::read_to_string(directory.join(entry["file"].as_str().unwrap())).unwrap();
        let prepared =
            match PreparedSourceScenario::new(&source, Default::default(), &Default::default()) {
                Ok(prepared) => prepared,
                Err(error) => {
                    failures.push(format!("{}: {error:?}", entry["id"]));
                    continue;
                }
            };
        let result = match prepared.run_batch(42).unwrap() {
            SourceTrialOutcome::Completed(trial) => trial,
            SourceTrialOutcome::Failed(result) => {
                failures.push(format!("{}: {:?}", entry["id"], result.diagnostic));
                continue;
            }
        };
        assert_eq!(result.relative_elapsed_us, 120_000_000, "{}", entry["id"]);
        if entry["id"].as_str().unwrap().starts_with("solo-") {
            assert!(
                result.rotation_warnings.is_empty(),
                "{}: {:?}",
                entry["id"],
                result.rotation_warnings
            );
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn source_hathor_charge_opener_spends_only_the_power_available_after_a_build_edit() {
    let preset = include_str!("../../../../../presets/studio/hathor-charge.nte");
    for (nodes, stages) in [("[1]", 3), ("[2]", 2), ("[]", 0)] {
        let source = preset.replacen("awakening=[1]", &format!("awakening={nodes}"), 1);
        let run = super::support::run_exported_source(&source);
        super::support::assert_completed_source(&run);
        assert_eq!(run.report.relative_elapsed_us, 120_000_000);
        let mut casts = run
            .request
            .actions
            .iter()
            .enumerate()
            .filter_map(|(index, action)| match action {
                GameActionCommand::InvokeAbility { ability_id, .. } => {
                    Some((index, ability_id.as_str()))
                }
                _ => None,
            });
        assert!(casts.any(|(_, id)| id == "GA_Hathor_UltraSkill"));
        let combo: Vec<_> = casts
            .take_while(|(_, id)| *id == "GA_Hathor_Skill")
            .collect();
        assert_eq!(combo.len(), stages, "{nodes}");
        // Waiting through recovery can repeat stage one with the same button count.
        for ((index, _), packet) in combo.into_iter().zip([
            "GE_Player_Hathor_Skill5_Damage",
            "GE_Player_Hathor_Skill6_Damage",
            "GE_Player_Hathor_Skill9_Damage",
        ]) {
            assert!(
                run.report.hit_receipts.iter().any(|hit| {
                    hit.command_index == Some(index)
                        && run
                            .report
                            .hit_metadata(hit)
                            .unwrap()
                            .packet
                            .damage_effect_id
                            == packet
                }),
                "{nodes}: missing {packet}"
            );
        }
    }
}

#[test]
fn source_curated_arcs_preserve_nanally_bursts_and_black_tome_visits() {
    let tiger = crate::weapons::tiger_tally::arc::ABILITY;
    let tome = crate::weapons::black_book::arc::ABILITY;
    for (name, source, arc, presses) in [
        (
            "nanally-blossom",
            include_str!("../../../../../presets/studio/nanally-blossom.nte"),
            tiger,
            6,
        ),
        (
            "nanally-dream",
            include_str!("../../../../../presets/studio/nanally-dream.nte"),
            tiger,
            7,
        ),
        (
            "nanally-hexed",
            include_str!("../../../../../presets/studio/nanally-hexed.nte"),
            tiger,
            6,
        ),
        (
            "zankou-insight",
            include_str!("../../../../../presets/studio/zankou-insight.nte"),
            tome,
            3,
        ),
        (
            "zankou-blackbird",
            include_str!("../../../../../presets/studio/zankou-blackbird.nte"),
            tome,
            4,
        ),
    ] {
        let run = PreparedSourceScenario::new(source, Default::default(), &Default::default())
            .unwrap()
            .run(42)
            .unwrap();
        assert!(
            run.report.execution_completed,
            "{name}: {:?}",
            run.diagnostic
        );
        assert_eq!(run.report.relative_elapsed_us, 120_000_000, "{name}");
        assert_eq!(
            run.report
                .player_input_receipts
                .iter()
                .filter(|input| input.ability_id.as_deref() == Some(arc))
                .count(),
            presses,
            "{name}: Arc presses",
        );
        if arc == tiger {
            let bursts = |id: &str| {
                run.request.actions.iter().filter(|action| {
                matches!(action, GameActionCommand::InvokeAbility { ability_id, .. } if ability_id == id)
            }).count()
            };
            assert_eq!(bursts("GA_Nanally_UltraSkill"), presses, "{name}");
            if name == "nanally-hexed" {
                assert_eq!(bursts("GA_Radio072_UltraSkill"), 4, "{name}");
                assert_eq!(bursts("GA_Female046_UltraSkill"), 7, "{name}");
            }
            if matches!(name, "nanally-hexed" | "nanally-dream") {
                assert!(
                    run.report
                        .trace
                        .iter()
                        .any(|event| event.event_kind == "reaction_hexed_applied"),
                    "{name} must activate Hexed"
                );
            }
        }
    }
}

#[test]
fn source_insight_keeps_late_support_skills_and_completes_relative_horizon() {
    let source = include_str!("../../../../../presets/studio/zankou-insight.nte");
    let prepared =
        PreparedSourceScenario::new(source, Default::default(), &Default::default()).unwrap();
    let result = prepared.run(42).unwrap();
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    assert!(result.diagnostic.is_none());
    assert_eq!(result.report.relative_elapsed_us, 120_000_000);
    let pauses = ntesim_core::kernel::timing::merge_intervals(
        result
            .report
            .timer_pauses
            .as_ref()
            .unwrap()
            .iter()
            .map(|pause| [pause.start_absolute_us, pause.end_absolute_us])
            .collect(),
    );
    // Completion alone passed with the old carry-only tail. Require actual
    // admitted Skills from all three supports in the final thirty seconds.
    for support in [1, 2, 3] {
        assert!(
            result.request.actions.iter().any(|command| {
                let GameActionCommand::InvokeAbility {
                    timestamp_us,
                    actor_index,
                    ability_id,
                    ..
                } = command
                else {
                    return false;
                };
                let paused: u64 = pauses
                    .iter()
                    .map(|[start, end]| timestamp_us.min(end).saturating_sub(*start))
                    .sum();
                *actor_index == support
                    && ability_id.ends_with("_Skill")
                    && timestamp_us - paused > 90_000_000
            }),
            "support {support} has no late Skill"
        );
    }
    super::assert_native_replay(&result);
}

#[test]
fn source_s5_opening_and_second_skill_apply_zero_defense_ignore() {
    let (opening, _) = include_str!("../../../../../presets/studio/s5.nte")
        .split_once("# Refresh support skills")
        .unwrap();
    let opening = opening
        .replace("iteration=1000 duration=120", "iteration=1 duration=45")
        .replace(
            "zero add cartridge=speedyhedgehog count=4",
            "zero add cartridge=lostradiance count=4",
        );
    let source = format!(
        "{opening}
        sakiri swap; wait(0.6); zero swap; wait(0.6);
        wait_until(27); while .zero.skill.cd>0 {{wait(.zero.skill.cd);}}
        zero skill; wait(.duration);"
    );
    let result = PreparedSourceScenario::new(&source, Default::default(), &Default::default())
        .unwrap()
        .run(42)
        .unwrap();
    assert!(
        result.report.success && result.report.execution_completed,
        "{:?}",
        result.diagnostic
    );
    assert!(result.diagnostic.is_none());
    let casts: Vec<_> = result
        .request
        .actions
        .iter()
        .enumerate()
        .filter_map(|(index, command)| {
            matches!(command, GameActionCommand::InvokeAbility { actor_index: 2, ability_id, .. }
                if ability_id == "GA_Female046_Skill")
            .then_some(index)
        })
        .collect();
    assert_eq!(casts.len(), 2);
    // The later Skill reaches Zero's 75% execution while both 25% Lost Radiance
    // and 5% Iroi support apply. It must not fail the exact formula at 105%.
    assert!(result.report.hit_receipts.iter().any(|hit| {
        hit.actor_index == 2
            && result
                .report
                .hit_metadata(hit)
                .unwrap()
                .packet
                .damage_effect_id
                == "GE_Player_Female046_Skill_Kill_Damage_lv1"
            && hit.command_index == Some(casts[1])
    }));
    super::assert_native_replay(&result);
}

#[test]
fn source_baselines_execute_every_a0_owner_twice_with_saved_native_replay() {
    let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut failures = Vec::new();
    for owner in crate::registry::character_descriptors().unwrap() {
        let path = match owner.slug {
            "mint" => directory.join("mint-native-cycles.nte"),
            "chaos" => directory.join("chaos-native-cycles.nte"),
            "nanally" => directory.join("../presets/native/nanally-full-kit.nte"),
            name => directory.join("baselines").join(format!("{name}.nte")),
        };
        let source = std::fs::read_to_string(&path).unwrap();
        let prepared =
            match PreparedSourceScenario::new(&source, Default::default(), &Default::default()) {
                Ok(prepared) => prepared,
                Err(error) => {
                    failures.push(format!("{}: {error:?}", owner.slug));
                    continue;
                }
            };
        let saved =
            serde_json::from_slice(&serde_json::to_vec(&prepared.export()).unwrap()).unwrap();
        let restored = PreparedSourceScenario::from_export(&saved, &Default::default()).unwrap();
        let result = restored.run(42).unwrap();
        if !result.report.success || !result.report.execution_completed {
            failures.push(format!(
                "{}: {:?}; {:?}",
                owner.slug, result.diagnostic, result.report.halt_diagnostic
            ));
            continue;
        }
        assert_eq!(result.source, source);
        assert_eq!(result.request.actors[0].character_id, owner.character_id);
        assert!(
            !result.request.actors[0].weapon_id.is_empty(),
            "{} equipped build",
            owner.slug
        );
        assert_eq!(result.request.actors[0].awakening.count(), 0);
        assert_eq!(
            result.report.relative_elapsed_us,
            result.request.relative_duration_us
        );
        assert!(result.report.hits_settled > 0);
        if result.report.quality != ntesim_contracts::Quality::Modeled {
            failures.push(format!(
                "{}: quality {:?}",
                owner.slug, result.report.quality,
            ));
        }
        assert!(result.report.game_dps_computed);
        for action in ["Skill", "UltraSkill"] {
            let count = result.request.actions.iter().filter(|command| matches!(command,
                GameActionCommand::InvokeAbility {actor_index: 0, ability_id, ..}
                if ability_id.contains(action) && (action == "UltraSkill" || !ability_id.contains("UltraSkill"))
            )).count();
            assert!(count >= 2, "{} continuing {action}: {count}", owner.slug);
        }
        // Full report equality includes costs, targets, state/expiry timelines,
        // pending effects, owner resources, seeded draws and actual inputs.
        super::assert_native_replay(&result);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn source_build_access_reaches_every_weapon_refinement_and_set_threshold() {
    let owners = crate::registry::character_descriptors().unwrap();
    for weapon in ntesim_data::weapon_definitions::definitions() {
        let owner = owners
            .iter()
            .find(|owner| {
                ntesim_data::character::definition(&owner.character_id)
                    .unwrap()
                    .weapon_group
                    == weapon.group
            })
            .unwrap();
        let fons = if weapon.native_id == "fork_mamen" {
            " fons=0"
        } else {
            ""
        };
        for refinement in 1..=5 {
            let source = format!(
                "options stop=victory crit=random;
                {} char lvl=80/80 awakening=0 talent=8;
                {} add weapon={} refine={refinement}{fons};
                target hp=100000000 def=1080 resist%=0.2; active {}; {} attack;",
                owner.slug,
                owner.slug,
                weapon.native_id.to_ascii_lowercase(),
                owner.slug,
                owner.slug
            );
            let result =
                PreparedSourceScenario::new(&source, Default::default(), &Default::default())
                    .unwrap_or_else(|error| panic!("{} R{refinement}: {error:?}", weapon.native_id))
                    .run(42)
                    .unwrap();
            assert!(
                result.report.success && result.report.execution_completed,
                "{} R{refinement}: {:?}",
                weapon.native_id,
                result.diagnostic
            );
            assert_eq!(
                result.request.actors[0].weapon_id,
                format!("weapon:{}", weapon.native_id.to_ascii_lowercase())
            );
            assert_eq!(result.request.actors[0].weapon_tier, refinement);
            assert_eq!(
                result.report.quality,
                ntesim_contracts::Quality::Modeled,
                "{} R{refinement}",
                weapon.native_id
            );
        }
    }
    for set in ntesim_data::set_definitions::SETS {
        for count in [2, 4] {
            let source = format!(
                "options stop=victory crit=random;
                mint char lvl=80/80 awakening=0 talent=8;
                mint add weapon=fork_appliance refine=1;
                mint add cartridge={} count={count};
                target hp=100000000 def=1080 resist%=0.2; active mint; mint skill, attack;",
                set.title
                    .to_ascii_lowercase()
                    .replace(|c: char| !c.is_ascii_alphanumeric(), "")
            );
            let result =
                PreparedSourceScenario::new(&source, Default::default(), &Default::default())
                    .unwrap_or_else(|error| panic!("{} {count}pc: {error:?}", set.native_id))
                    .run(42)
                    .unwrap();
            assert!(
                result.report.success && result.report.execution_completed,
                "{} {count}pc: {:?}",
                set.native_id,
                result.diagnostic
            );
            assert_eq!(
                result.request.actors[0].set_id,
                Some(format!("set:{}", set.native_id))
            );
            assert_eq!(
                result.report.quality,
                ntesim_contracts::Quality::Modeled,
                "{} {count}pc",
                set.native_id
            );
            super::assert_native_replay(&result);
        }
    }
}
