use super::definition::CliCommand;
use clap::ArgMatches;

struct Arguments<'a>(&'a ArgMatches);

impl<'a> Arguments<'a> {
    fn optional(&self, id: &str) -> Option<&'a str> {
        self.0.get_one::<String>(id).map(String::as_str)
    }

    fn required(&self, id: &str) -> Result<&'a str, String> {
        self.optional(id)
            .ok_or_else(|| format!("missing required argument: {id}"))
    }
}

pub(crate) fn parse_command(matches: &ArgMatches) -> Result<CliCommand<'_>, String> {
    let (sub_name, sub_m) = matches.subcommand().ok_or("missing command")?;
    let args = Arguments(sub_m);

    if let Some(cmd) = parse_synthetic_command(sub_name, &args)? {
        return Ok(cmd);
    }
    if let Some(cmd) = parse_stats_command(sub_name, &args)? {
        return Ok(cmd);
    }
    if let Some(cmd) = parse_game_command(sub_name, &args)? {
        return Ok(cmd);
    }
    if let Some(cmd) = parse_package_command(sub_name, &args)? {
        return Ok(cmd);
    }
    Err(format!("unhandled command: {sub_name}"))
}

fn parse_synthetic_command<'a>(
    sub_name: &str,
    args: &Arguments<'a>,
) -> Result<Option<CliCommand<'a>>, String> {
    let cmd = match sub_name {
        "run-synthetic" => CliCommand::RunSynthetic {
            input: args.required("fixture")?,
        },
        "run-rotation-synthetic" => {
            let seed = args
                .optional("seed")
                .map(str::parse::<u64>)
                .transpose()
                .map_err(|_| "seed must be an unsigned 64-bit integer")?;
            CliCommand::RunRotationSynthetic {
                input: args.required("fixture")?,
                rotation: args.required("rotation")?,
                seed,
            }
        }
        "batch-rotation-synthetic" => CliCommand::BatchRotationSynthetic {
            input: args.required("fixture")?,
            rotation: args.required("rotation")?,
            request: args.required("seeds")?,
        },
        "compare-rotation-synthetic" => CliCommand::CompareRotationSynthetic {
            left_input: args.required("base_json")?,
            left_source: args.required("base_nte")?,
            right_input: args.required("cand_json")?,
            right_source: args.required("cand_nte")?,
            request: args.required("seeds")?,
        },
        "search-rotation-synthetic" => CliCommand::SearchRotationSynthetic {
            input: args.required("fixture")?,
            request: args.required("search")?,
        },
        "check-cycles-synthetic" => CliCommand::CheckCyclesSynthetic {
            input: args.required("fixture")?,
            source: args.required("rotation")?,
            checks: args.required("checks")?,
        },
        _ => return Ok(None),
    };
    Ok(Some(cmd))
}

fn parse_stats_command<'a>(
    sub_name: &str,
    args: &Arguments<'a>,
) -> Result<Option<CliCommand<'a>>, String> {
    let cmd = match sub_name {
        "project-studio-actor" => CliCommand::ProjectStudioActor {
            input: args.required("request")?,
        },
        "project-studio-actors" => CliCommand::ProjectStudioActors {
            input: args.required("requests")?,
        },
        "character-stats" => CliCommand::CharacterStats {
            input: args.required("request")?,
        },
        "weapon-stats" => CliCommand::WeaponStats {
            input: args.required("request")?,
        },
        "weapon-passive-values" => CliCommand::WeaponPassiveValues {
            input: args.required("request")?,
        },
        "damage-values" => CliCommand::DamageValues {
            input: args.required("request")?,
        },
        "build-stats" => CliCommand::BuildStats {
            input: args.required("request")?,
        },
        "team-stats" => CliCommand::TeamStats {
            input: args.required("request")?,
        },
        "combat-stats" => CliCommand::CombatStats {
            input: args.required("request")?,
        },
        "lifecycle-stats" => CliCommand::LifecycleStats {
            input: args.required("request")?,
        },
        "dispatch-stats" => CliCommand::DispatchStats {
            input: args.required("request")?,
        },
        "timing-stats" => CliCommand::TimingStats {
            input: args.required("request")?,
        },
        "reaction-stats" => CliCommand::ReactionStats {
            input: args.required("request")?,
        },
        "execution-stats" => CliCommand::ExecutionStats {
            input: args.required("request")?,
        },
        _ => return Ok(None),
    };
    Ok(Some(cmd))
}

fn parse_game_command<'a>(
    sub_name: &str,
    args: &Arguments<'a>,
) -> Result<Option<CliCommand<'a>>, String> {
    let cmd = match sub_name {
        "batch-script" => CliCommand::BatchScript {
            source: args.required("source")?,
            request: args.required("request")?,
        },
        "export-script" => CliCommand::ExportScript {
            source: args.required("source")?,
            output: args.required("output")?,
        },
        "replay-script" => CliCommand::ReplayScript {
            input: args.required("input")?,
        },
        "search-scripts" => CliCommand::SearchScripts {
            request: args.required("request")?,
            checkpoint: args.optional("checkpoint"),
        },
        "compare-scripts" => CliCommand::CompareScripts {
            baseline: args.required("baseline")?,
            candidate: args.required("candidate")?,
            request: args.required("request")?,
        },
        "compile-script" | "validate-script" => CliCommand::CompileScript {
            source: args.required("source")?,
            validate_only: sub_name == "validate-script",
        },
        "run-script" => CliCommand::RunScript {
            source: args.required("source")?,
            stop_after_inputs: args.optional("stop-after-inputs"),
            resume: args.optional("resume"),
            cancel_file: args.optional("cancel-file"),
        },
        "run-compiled-script" => CliCommand::RunCompiledScript {
            input: args.required("input")?,
        },
        "inspect-script" => CliCommand::InspectScript {
            source: args.required("source")?,
        },
        "run-game" => CliCommand::RunGame {
            input: args.required("scenario")?,
        },
        "run-game-program" => CliCommand::RunGameProgram {
            input: args.required("program")?,
        },
        "run-game-suite" => CliCommand::RunGameSuite {
            input: args.required("scenarios")?,
        },
        "run-game-built" => CliCommand::RunGameBuilt {
            input: args.required("request")?,
        },
        "batch-game" => CliCommand::BatchGame {
            input: args.required("scenario")?,
            batch: args.required("batch")?,
        },
        "batch-game-built" => CliCommand::BatchGameBuilt {
            input: args.required("build_request")?,
            batch: args.required("batch")?,
        },
        _ => return Ok(None),
    };
    Ok(Some(cmd))
}

fn parse_package_command<'a>(
    sub_name: &str,
    args: &Arguments<'a>,
) -> Result<Option<CliCommand<'a>>, String> {
    let cmd = match sub_name {
        "studio-build-catalog" => CliCommand::StudioBuildCatalog,
        "published-variants" => CliCommand::PublishedVariants {
            input: args.optional("variants"),
        },
        "built-variants" => {
            let first = args.required("variants_or_request")?;
            let second = args.optional("request");
            let (csv_path, input) = match second {
                Some(req) => (Some(first), req),
                None => (None, first),
            };
            CliCommand::BuiltVariants { csv_path, input }
        }
        "profile-audit" => CliCommand::ProfileAudit {
            input: args.optional("variants"),
        },
        "recommended-gear" => CliCommand::RecommendedGear,
        "search-builds" => CliCommand::SearchBuilds {
            input: args.optional("variants"),
        },
        "compositions" => CliCommand::Compositions {
            variants_csv: args.optional("variants"),
        },
        "acceptance-spec" => CliCommand::AcceptanceSpec {
            out_dir: args.optional("output_dir"),
        },
        "validate-finalist" => {
            let first = args.required("variants_or_request")?;
            let second = args.optional("request");
            let (variants_csv, input) = match second {
                Some(req) => (Some(first), req),
                None => (None, first),
            };
            CliCommand::ValidateFinalist {
                variants_csv,
                input,
            }
        }
        "verify-tabular" => CliCommand::VerifyTabular {
            fixture_path: args.optional("fixture"),
        },
        "pilot" => CliCommand::Pilot {
            input: args.optional("request"),
            checkpoint: args.optional("checkpoint"),
        },
        "acceptance-run" => CliCommand::AcceptanceRun {
            input: args.optional("request"),
            checkpoint: args.optional("checkpoint"),
            variants_csv: args.optional("variants"),
            conditions_json: args.optional("conditions"),
        },
        _ => return Ok(None),
    };
    Ok(Some(cmd))
}
