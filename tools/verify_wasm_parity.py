#!/usr/bin/env python3
"""Native CLI vs WebAssembly parity for retained source/game APIs.

Validates that ntesim-wasm produces identical deterministic gameplay output,
RNG draws, arithmetic fractions and event timelines as
the native Rust engine across all canonical scenarios.
"""

import argparse
import hashlib
import json
import os
import subprocess
import sys
from pathlib import Path
from verification_workspace import temporary_directory

ROOT = Path(__file__).resolve().parents[1]
CLI_PATH = ROOT / "target" / "debug" / ("ntesim.exe" if os.name == "nt" else "ntesim")
WASM_PATH = ROOT / "target" / "wasm-bindgen" / "ntesim_wasm_bg.wasm"
VERIFICATION_JSON = ROOT / "cache" / "verification" / "wasm-parity.json"


def compare_exact_report(pair):
    """Compare every shared report field before publishing the summary."""
    kind = pair["id"]
    wasm = json.loads(pair["wasm"])
    native = json.loads(pair["native"])
    if kind == "game_suite":
        native = native["reports"]
    elif kind.startswith("source:"):
        wasm = wasm["data"]
    # Python equality alone accepts true in place of 1. Preserve JSON types
    # and arbitrary-size integers while ignoring object key order.
    if json.dumps(wasm, sort_keys=True) != json.dumps(native, sort_keys=True):
        raise AssertionError(f"Exact full report mismatch: {kind}")


def run_node_parity(extra_scenarios=()):
    script = f"""
const fs = require('fs');
const assert = require('node:assert/strict');
const {{ execFileSync }} = require('child_process');
const {{ parseLosslessJson }} = require('./crates/wasm/js/lossless-json.js');
const {{ NtesimWasm }} = require('./crates/wasm/js/ntesim.js');

async function main() {{
    const [suitePath, cliPath, wasmPath] = process.argv.slice(1);
    const wasmBytes = fs.readFileSync(wasmPath);
    const wasm = await NtesimWasm.create(wasmBytes);
    const results = {{}};
    // Preserve raw JSON for Python's arbitrary-precision comparison of Rust u128 fields.
    results.exact_reports = [];

    // 1. Version check
    const wasmVer = wasm.version();
    results['version'] = {{
        version: wasmVer.version,
        content_id: wasmVer.content_id,
        content_cutoff: wasmVer.content_cutoff,
        status: wasmVer.status,
        game_dps_computed: wasmVer.game_dps_computed,
        adapter: wasmVer.adapter,
        target_arch: wasmVer.target_arch,
    }};

    // Authored source parity includes the complete source execution, not just totals.
    results['source_scenarios'] = {{}};
    for (const path of [
        './presets/native/live-control.nte',
        './presets/studio/s1.nte',
        './presets/studio/hotori-blossom.nte',
    ]) {{
        const source = fs.readFileSync(path, 'utf8');
        const payload = {{ source }};
        const binary = wasm.invoke('run_script', payload);
        const raw = wasm.exportJson('invoke', {{ action: 'run_script', payload }});
        assert.deepStrictEqual(binary, parseLosslessJson(raw), 'Binary/JSON source mismatch');
        const native = execFileSync(cliPath, ['run-script', path], {{ encoding: 'utf8', maxBuffer: 80 * 1024 * 1024 }});
        assert.deepStrictEqual(binary.data, parseLosslessJson(native), 'Complete source report differs: ' + path);
        const report = binary.data.execution.report;
        assert.equal(report.execution_completed, true);
        assert.equal(report.invariants_passed, true);
        results.exact_reports.push({{id: 'source:' + path, wasm: raw, native}});
        results['source_scenarios'][path] = {{
            total_damage_exact: report.total_damage_exact,
            events_processed: report.total_events_processed,
        }};
    }}

    // S1 through S5 structured game scenarios remain an independent integration boundary.
    const gameScenarios = [
        {{ id: 's1', name: 'S1 Mint A0', path: './examples/game-scenario.json' }},
        {{ id: 's2', name: 'S2 Mint+Sakiri', path: './examples/s2-game-scenario.json' }},
        {{ id: 's3', name: 'S3 Mint+Sakiri+Zero', path: './examples/s3-game-scenario.json' }},
        {{ id: 's4', name: 'S4 Mint+Sakiri+Zero+Iroi', path: './examples/s4-game-scenario.json' }},
        {{ id: 's5', name: 'S5 Full published', path: './examples/s5-game-scenario.json' }},
    ];
    gameScenarios.push(...{json.dumps(list(extra_scenarios))});

    // Execute the current-content native scenario suite once. Passing raw
    // JSON fragments keeps large integer tokens exact across the CLI boundary.
    const suiteRaw = '[' + gameScenarios.map(sc => fs.readFileSync(sc.path, 'utf8').trim()).join(',') + ']';
    fs.writeFileSync(suitePath, suiteRaw);
    const cliSuiteRaw = execFileSync(cliPath, ['run-game-suite', suitePath], {{ encoding: 'utf8', maxBuffer: 80 * 1024 * 1024 }});
    const cliSuite = parseLosslessJson(cliSuiteRaw);
    assert.equal(cliSuite.execution_completed, true, 'Native game scenario suite did not complete');
    assert.equal(cliSuite.reports.length, gameScenarios.length, 'Native game scenario suite report count differs');

    results['game_scenarios'] = {{}};
    const wasmReportRaws = [];
    for (const [index, sc] of gameScenarios.entries()) {{
        const raw = fs.readFileSync(sc.path, 'utf8');
        // The WASM wrapper accepts a raw JSON string, preserving every integer
        // token before Rust deserializes it.
        const wasmRes = wasm.simulateGame(raw);
        const wasmRaw = wasm.exportJson('simulate_game', raw);
        assert.deepStrictEqual(wasmRes, parseLosslessJson(wasmRaw), 'Binary/JSON report mismatch');
        const cliRes = cliSuite.reports[index];
        wasmReportRaws.push(wasmRaw);
        assert.deepStrictEqual(wasmRes, cliRes, 'Complete engine report differs: ' + sc.id);

        assert.match(wasmRes.total_damage_exact, /^[0-9]+[/][1-9][0-9]*$/);
        results['game_scenarios'][sc.id] = {{
            name: sc.name,
            total_damage_exact: wasmRes.total_damage_exact,
            events_processed: wasmRes.total_events_processed,
            hits_settled: wasmRes.hits_settled,
            invariants_passed: wasmRes.invariants_passed,
        }};
    }}
    // Compare raw JSON at Python's arbitrary precision, without reconstructing
    // native reports from parsed JavaScript objects.
    results.exact_reports.push({{id: 'game_suite', wasm: '[' + wasmReportRaws.join(',') + ']', native: cliSuiteRaw}});

    // Universal invoke metadata isolation check
    const invokeRes = wasm.invoke('version', {{}});
    results['invoke_envelope'] = {{
        status: invokeRes.status,
        action: invokeRes.action,
        environment: invokeRes.environment,
        data_status: invokeRes.data.status,
        metadata_isolated: invokeRes.environment.adapter === 'ntesim-wasm' && invokeRes.data.status === 'INCOMPLETE',
    }};

    console.log(JSON.stringify(results, null, 2));
}}

main().catch(err => {{
    console.error(err);
    process.exit(1);
}});
"""
    with temporary_directory(prefix="wasm-parity-suite-") as workspace:
        result = subprocess.run(
            ["node", "-e", script, str(Path(workspace) / "requests.json"), str(CLI_PATH), str(WASM_PATH)],
            cwd=str(ROOT),
            capture_output=True,
            text=True,
            check=False,
        )
    if result.returncode != 0:
        raise RuntimeError(result.stderr)
    results = json.loads(result.stdout)
    for pair in results.pop("exact_reports"):
        compare_exact_report(pair)
    # Emit the existing receipt flags only after all comparisons succeeded.
    for group in ("source_scenarios", "game_scenarios"):
        for report in results[group].values():
            report["zero_epsilon_match"] = True
    return results


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, default=VERIFICATION_JSON, help='Verification receipt destination')
    parser.add_argument('--scenario', type=Path, action='append', default=[], help='Additional compiled game scenario to compare')
    args = parser.parse_args()
    print("Running retained source/game Native/WASM parity verification...")
    if not CLI_PATH.exists():
        print(f"Error: native CLI binary not found at {CLI_PATH}", file=sys.stderr)
        sys.exit(1)
    if not WASM_PATH.exists():
        print(f"Error: WASM release binary not found at {WASM_PATH}", file=sys.stderr)
        sys.exit(1)

    with temporary_directory(prefix="talent-parity-") as workspace:
        scenarios = []
        for name, talents, awakening in [
            ("mint-talents-1-2-3", [1, 2, 3], 0),
            ("mint-talents-1-10-3", [1, 10, 3], 0),
            ("mint-talents-10-a6", [10, 10, 10], 6),
        ]:
            scenario = json.loads((ROOT / "examples/game-scenario.json").read_text(encoding="utf-8"))
            scenario["actors"][0].update(talent_levels=talents, character_max_level=80, awakening=list(range(1, awakening + 1)))
            path = Path(workspace) / (name + ".json")
            path.write_text(json.dumps(scenario), encoding="utf-8")
            scenarios.append({"id": name, "name": name, "path": path.as_posix()})
        for index, path in enumerate(args.scenario):
            scenarios.append({"id": f"additional-{index}-{path.stem}", "name": path.stem, "path": path.resolve().as_posix()})
        parity_results = run_node_parity(scenarios)

    verification_data = {
        "schema_version": 1,
        "stage": "H1",
        "title": "Thin WebAssembly Adapter and Native/WASM Parity Verification",
        "content_cutoff": "2026-10-04",
        "content_id": "ntesim-current",
        "status": "INCOMPLETE",
        "game_dps_computed": False,
        "acceptance_ready": True,
        "adapter": "ntesim-wasm",
        "target_arch": "wasm32-unknown-unknown",
        "wasm_binary_size_bytes": WASM_PATH.stat().st_size,
        "wasm_binary_sha256": hashlib.sha256(WASM_PATH.read_bytes()).hexdigest(),
        "parity_summary": {
            "version_parity": parity_results["version"],
            "source_scenarios_zero_epsilon_parity": parity_results["source_scenarios"],
            "game_scenarios_zero_epsilon_parity": parity_results["game_scenarios"],
            "invoke_envelope_metadata_isolation": parity_results["invoke_envelope"],
        },
        "all_parity_scenarios_passed": (
            all(sc["zero_epsilon_match"] for sc in parity_results["source_scenarios"].values())
            and all(sc["zero_epsilon_match"] for sc in parity_results["game_scenarios"].values())
            and parity_results["invoke_envelope"]["metadata_isolated"]
        ),
    }

    if not verification_data["all_parity_scenarios_passed"]:
        raise AssertionError("Native/WASM parity failed")
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(verification_data, indent=2), encoding="utf-8")
    print(f"Wrote verification artifact to {args.output}")
    print("All retained source/game native/WASM parity checks PASSED with zero epsilon!")


if __name__ == "__main__":
    main()
