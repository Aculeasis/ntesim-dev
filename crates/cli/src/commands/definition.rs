use clap::{Parser, Subcommand};
use serde_json::Value;

#[derive(Debug, Parser)]
#[command(
    name = "ntesim",
    version,
    about = "Universal combat and damage simulator for Neverness to Everness (NTE)",
    arg_required_else_help = true
)]
pub(crate) struct Cli {
    /// Save command/JSON-encoding measurements to a new file
    #[arg(long, global = true, value_name = "NEW_JSON_PATH")]
    pub profile: Option<String>,
    #[command(subcommand)]
    pub command: CliCommand,
}

pub(crate) fn completion(report: Value, pointers: &[&str]) -> Result<(Value, bool), String> {
    let complete = pointers
        .iter()
        .all(|pointer| report.pointer(pointer) == Some(&Value::Bool(true)));
    Ok((report, complete))
}

pub(crate) fn game_completed(report: &Value) -> bool {
    report["success"] == true
        && report["execution_completed"] == true
        && report["invariants_passed"] == true
}

pub(crate) fn source_completion(response: impl serde::Serialize) -> Result<(Value, bool), String> {
    let value = serde_json::to_value(response).map_err(|e| e.to_string())?;
    let complete = game_completed(&value["execution"]["report"]);
    Ok((value, complete))
}

#[derive(Debug, PartialEq, Eq, Subcommand)]
pub(crate) enum CliCommand {
    /// Fit a two- or four-piece cartridge and maximize specialization on a character's console
    PlanConsole {
        /// Character slug from the script
        character: String,
        /// Cartridge slug from the script
        cartridge: String,
        /// Required cartridge shapes (2 or 4)
        #[arg(long, default_value_t = 4)]
        count: u32,
        /// Add comparison substats for the fitted modules and S cartridge
        #[arg(long, value_parser = ["crit", "support", "ci", "bi", "hp-bi"])]
        recipe: Option<String>,
        /// Include a level-20 orange cartridge main (e.g. cd, atk, ci, chaos)
        #[arg(long)]
        main: Option<String>,
    },
    /// Project static stats for a single actor
    ProjectStudioActor {
        #[arg(value_name = "request")]
        input: String,
    },
    /// Project static stats for multiple actors
    ProjectStudioActors {
        #[arg(value_name = "requests")]
        input: String,
    },
    /// Compute character progression stats
    CharacterStats {
        #[arg(value_name = "request")]
        input: String,
    },
    /// Compute weapon base and scaling stats
    WeaponStats {
        #[arg(value_name = "request")]
        input: String,
    },
    /// Extract weapon passive parameter figures
    WeaponPassiveValues {
        #[arg(value_name = "request")]
        input: String,
    },
    /// Extract damage effect rows and parameters
    DamageValues {
        #[arg(value_name = "request")]
        input: String,
    },
    /// Compile full character build stats
    BuildStats {
        #[arg(value_name = "request")]
        input: String,
    },
    /// Compile team synergy and static buffs
    TeamStats {
        #[arg(value_name = "request")]
        input: String,
    },
    /// Inspect combat attribute calculations
    CombatStats {
        #[arg(value_name = "request")]
        input: String,
    },
    /// Inspect actor lifecycle timeline
    LifecycleStats {
        #[arg(value_name = "request")]
        input: String,
    },
    /// Inspect event dispatching
    DispatchStats {
        #[arg(value_name = "request")]
        input: String,
    },
    /// Inspect hit and ability delays
    TimingStats {
        #[arg(value_name = "request")]
        input: String,
    },
    /// Inspect elemental reaction tables
    ReactionStats {
        #[arg(value_name = "request")]
        input: String,
    },
    /// Inspect low-level execution engine stats
    ExecutionStats {
        #[arg(value_name = "request")]
        input: String,
    },
    /// Export exact native source reports and causal CSV tables into a new directory
    ExportScript {
        #[arg(value_name = "source")]
        source: String,
        #[arg(value_name = "output")]
        output: String,
    },
    /// Export and verify a concrete single-seed rotation as a standalone NTE script
    FlattenScript {
        #[arg(value_name = "source")]
        source: String,
        /// New standalone NTE file (optional with --compact)
        #[arg(value_name = "output", required_unless_present = "compact")]
        output: Option<String>,
        /// Print verified character visits and button sequences as text instead of JSON
        #[arg(long)]
        compact: bool,
        /// Start a round on every switch to this character (defaults to the first recurring swap)
        #[arg(long, requires = "compact", value_name = "ACTOR")]
        round_start: Option<String>,
        /// Override the authored seed (nonnegative safe integer)
        #[arg(long, allow_negative_numbers = true, value_name = "SEED")]
        seed: Option<String>,
        /// Omit per-input timestamp and source-location comments
        #[arg(long)]
        no_timing_comments: bool,
    },
    /// Reconcile a saved report.json against source execution and native replay
    ReplayScript {
        #[arg(value_name = "input")]
        input: String,
    },
    /// Run an authored native script over explicit seeds and budgets
    BatchScript {
        #[arg(value_name = "source")]
        source: String,
        #[arg(value_name = "request")]
        request: String,
    },
    /// Search explicit authored source variants with trial-boundary checkpoints
    SearchScripts {
        #[arg(value_name = "request")]
        request: String,
        #[arg(value_name = "checkpoint")]
        checkpoint: Option<String>,
    },
    /// Compare native scripts on common seeds and compatible dummy assumptions
    CompareScripts {
        #[arg(value_name = "baseline")]
        baseline: String,
        #[arg(value_name = "candidate")]
        candidate: String,
        #[arg(value_name = "request")]
        request: String,
    },
    /// Return the complete party and exact static stats without running a rotation
    InspectScript {
        #[arg(value_name = "source")]
        source: String,
    },
    /// Compile an NTE script using the shared Rust frontend
    CompileScript {
        #[arg(value_name = "source")]
        source: String,
    },
    /// Execute one source trial using the authored seed and live combat state
    RunScript {
        #[arg(value_name = "source")]
        source: String,
        /// Stop after N additional complete source inputs, retaining a replay checkpoint
        // Keep unsigned validation in the handler, including both negative spellings.
        #[arg(long, allow_negative_numbers = true, value_name = "N")]
        stop_after_inputs: Option<String>,
        /// Resume a source checkpoint JSON on the same source and engine
        #[arg(long, value_name = "TOKEN.json")]
        resume: Option<String>,
        /// Cooperatively stop at the next source input boundary when this file exists
        #[arg(long, value_name = "PATH")]
        cancel_file: Option<String>,
    },
    /// Execute a saved native source compile response with matching identities
    RunCompiledScript {
        #[arg(value_name = "input")]
        input: String,
    },
    /// Return structured NTE source diagnostics
    ValidateScript {
        #[arg(value_name = "source")]
        source: String,
    },
    /// Execute a single game scenario JSON
    RunGame {
        #[arg(value_name = "scenario")]
        input: String,
    },
    /// Execute a scenario with dynamic live program conditions
    RunGameProgram {
        #[arg(value_name = "program")]
        input: String,
    },
    /// Execute a suite of scenario requests
    RunGameSuite {
        #[arg(value_name = "scenarios")]
        input: String,
    },
    /// Compile a scenario from build request and execute
    RunGameBuilt {
        #[arg(value_name = "request")]
        input: String,
    },
    /// Generate catalog for web studio
    StudioBuildCatalog,
    /// Query recommended gear
    RecommendedGear,
}
