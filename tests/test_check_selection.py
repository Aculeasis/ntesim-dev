from pathlib import Path
import subprocess
import sys
import unittest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import checkpoint


class CheckSelectionTests(unittest.TestCase):
    def names(self, *paths):
        return {item["name"] for item in checkpoint.check_plan(ROOT, list(paths))}

    def test_boundary_matrix_separates_native_api_smoke_and_full_browser(self):
        cases = [
            (("docs/NTE_DSL.md",), {"local-links-and-formats", "web-tests"}, {"rust-tests"}),
            (("docs/DEVELOPMENT.md",), {"local-links-and-formats"}, {"rust-tests", "web-tests"}),
            (("clippy.toml",), {"rust-quality"}, {"rust-tests", "native-build"}),
            (("tools/wasm_bindings.py",), {"wasm-smoke", "wasm-build"}, {"web-tests"}),
            (("tools/verify_wasm_parity.py",), {"native-build", "wasm-build", "native-wasm-parity"}, {"web-tests", "parity-inputs"}),
            (("tools/checkpoint.py",), {"python-tests"}, {"rust-quality", "web-tests"}),
            ((".github/workflows/deploy-pages.yml",), {"python-tests"}, {"rust-tests", "web-tests"}),
            (("tools/pages_deploy.py",), {"python-tests"}, {"rust-tests", "web-tests"}),
            (("tools/studio_build.py",), {"python-tests", "web-tests", "wasm-build"}, {"rust-tests"}),
            (("tools/verifier-paths.txt",), {"python-tests"}, {"rust-tests", "wasm-build", "web-tests"}),
            (("crates/research/tests/fixtures/source-mean-overflow.json",), {"rust-tests"}, {"rust-format", "rust-quality", "wasm-build", "web-tests"}),
            (("presets/research/recommended-gear.csv",), {"rust-tests", "native-build", "wasm-build", "wasm-smoke"}, {"web-tests", "native-wasm-parity"}),
            (("crates/content/src/simulation/tests/ordinary_hit_energy.rs",),
             {"rust-tests", "rust-quality", "rust-format"}, {"wasm-build"}),
            (("crates/content/src/characters/mint/kit.rs",),
             {"rust-tests", "rust-quality", "native-build"},
             {"wasm-build", "native-wasm-parity", "web-tests", "web-types", "web-format", "wasm-smoke"}),
            (("crates/wasm/src/source_api.rs",), {"wasm-build", "wasm-smoke", "native-build", "rust-tests"},
             {"native-wasm-parity", "web-tests", "web-types", "web-format"}),
            (("crates/content/src/dsl/inspection.rs",), {"wasm-build", "wasm-smoke", "native-build"}, {"web-tests"}),
            (("crates/content/src/simulation/model/request.rs",), {"wasm-build", "wasm-smoke"}, {"web-tests"}),
            (("crates/content/src/simulation/report/game.rs",), {"wasm-build", "wasm-smoke"}, {"web-tests"}),
            (("web/src/App.tsx",), {"web-types", "web-format", "web-tests", "wasm-build"}, {"rust-quality"}),
            (("tools/studio_teams.mts",), {"web-types", "web-format", "web-tests", "wasm-build"}, {"rust-quality"}),
            (("tools/browser_distribution.py",), {"web-tests", "wasm-build", "python-tests"}, {"rust-quality"}),
            (("tools/native_distribution.py",), {"web-tests", "wasm-build", "python-tests"}, {"rust-quality"}),
            (("licenses/pcg32-NOTICE.txt",), {"web-tests", "wasm-build"}, {"rust-quality"}),
            (("presets/studio/s1.nte",), {"native-build", "validate-script:presets/studio/s1.nte"},
             {"wasm-build", "web-tests", "validate-script:presets/studio/s2.nte"}),
            (("crates/wasm/js/wire.js",), {"web-tests", "wasm-build", "native-wasm-parity"}, set()),
            (("Cargo.lock",), {"wasm-build", "wasm-smoke"}, {"web-tests"}),
            ((".cargo/config.toml",), {"rust-tests", "native-build", "wasm-build", "wasm-smoke"}, {"web-tests"}),
        ]
        for paths, required, excluded in cases:
            with self.subTest(paths=paths):
                selected = self.names(*paths)
                self.assertLessEqual(required, selected)
                self.assertFalse(excluded & selected)
        plan = checkpoint.check_plan(ROOT, ["crates/core/src/lib.rs"])
        packages = next(item for item in plan if item["name"] == "rust-tests")["command"]
        for package in ("ntesim-core", "ntesim-content", "ntesim-research", "ntesim-cli"):
            self.assertIn(package, packages)
        self.assertNotIn("ntesim-wasm", packages)
        self.assertNotIn("wasm-build", {item["name"] for item in plan})

    def test_embedded_fixture_edits_select_consumers_and_expire_their_package_keys(self):
        for path, owner in (("examples/build-stats.json", "ntesim-data"),
                            ("reviews/s1-mint-a0/build.json", "ntesim-data"),
                            ("presets/studio/s1.nte", "ntesim-content"),
                            ("examples/game-scenario.json", "ntesim-content"),
                            ("crates/research/tests/fixtures/source-mean-overflow.nte", "ntesim-research"),
                            ("crates/research/tests/fixtures/source-mean-overflow.json", "ntesim-research")):
            with self.subTest(path=path):
                plan = checkpoint.check_plan(ROOT, [path])
                self.assertFalse({"wasm-build", "web-tests"} & {item["name"] for item in plan})
                command = next(item["command"] for item in plan if item["name"] == "rust-tests")
                consumers = {owner, "ntesim-cli"}
                if not path.startswith("reviews/"):
                    consumers.add("ntesim-wasm")
                for package in consumers | {"ntesim-core"}:
                    before, after = [checkpoint.package_check_key(ROOT, package, {path: {"oid": value}})
                                     for value in ("old", "new")]
                    if package in consumers:
                        self.assertIn(package, command)
                        self.assertNotEqual(before, after)
                    else:
                        self.assertEqual(before, after)

    def test_quality_config_and_web_launchers_are_check_inputs(self):
        quality = checkpoint.check("rust-quality", ["python"])
        self.assertIn("clippy.toml", checkpoint.check_inputs(quality, {"clippy.toml": {}}))
        web = checkpoint.check("web-tests", ["node"])
        self.assertIn("cache/web/node_modules/tsx/dist/loader.mjs", checkpoint.artifact_inputs(ROOT, web))

    def test_model_fixture_and_receipt_changes_select_their_consumers(self):
        required = {"rust-tests", "native-build"}
        for path in ("fixtures/energy.json", "research/energy-case.json", "reviews/energy-receipt.json"):
            with self.subTest(path=path):
                selected = self.names(path)
                self.assertLessEqual(required, selected)
                self.assertNotIn("rust-quality", selected)
                self.assertNotIn("rust-format", selected)
                self.assertFalse({"wasm-build", "web-tests", "native-wasm-parity"} & selected)

    def test_format_checks_precede_tooling_and_rust_tests(self):
        plan = checkpoint.check_plan(ROOT, ["crates/core/src/lib.rs", "web/src/App.tsx", "tools/checkpoint.py"])
        names = [item["name"] for item in plan]
        for formatter in ("rust-format", "web-format"):
            self.assertLess(names.index(formatter), names.index("python-tests"))
            self.assertLess(names.index(formatter), names.index("rust-tests"))

    def test_browser_parity_follows_builds_without_retired_batch_inputs(self):
        plan = checkpoint.check_plan(ROOT, ['web/src/App.tsx'])
        names = [item['name'] for item in plan]
        self.assertLess(names.index('wasm-build'), names.index('web-types'))
        for prerequisite in ('web-types', 'native-build', 'wasm-build'):
            self.assertLess(names.index(prerequisite), names.index('native-wasm-parity'))
        self.assertNotIn('parity-inputs', names)
        self.assertFalse(any(path.startswith('cache/reviews/') for path in
                             checkpoint.artifact_inputs(ROOT, checkpoint.check('native-wasm-parity', ['python']))))

    def test_milestone_smoke_is_bounded_and_full_browser_receipt_covers_it(self):
        path = "crates/content/src/characters/mint/kit.rs"
        plan = checkpoint.check_plan(ROOT, [path], wasm_smoke=True)
        names = {item["name"] for item in plan}
        self.assertLessEqual({"native-build", "wasm-build", "wasm-smoke"}, names)
        self.assertFalse({"web-types", "web-format", "web-tests", "native-wasm-parity"} & names)
        smoke = next(item for item in plan if item["name"] == "wasm-smoke")
        self.assertEqual(smoke["command"], ["node", "tools/web.mjs", "test",
                                          "tests/wasm_contract.test.mjs", "tests/wasm_loading.test.mjs"])
        packages = next(item for item in plan if item["name"] == "rust-tests")["command"]
        self.assertIn("ntesim-wasm", packages)
        full = [{**item, "exit_code": 0} for item in checkpoint.full_check_plan(ROOT, [path])]
        self.assertTrue(all(any(checkpoint.covers_check(done, item) for done in full) for item in plan))
        failed = next(item for item in full if item["name"] == "web-tests") | {"exit_code": 1}
        self.assertFalse(checkpoint.covers_check(failed, smoke))
        self.assertIn("target/wasm-bindgen/ntesim_wasm_bg.wasm", checkpoint.artifact_inputs(ROOT, smoke))
        native = checkpoint.check("native-build", ["python"])
        self.assertNotIn("target/wasm-bindgen/ntesim_wasm_bg.wasm", checkpoint.artifact_inputs(ROOT, native))
        self.assertIn("target/debug/ntesim.exe" if sys.platform == "win32" else "target/debug/ntesim",
                      checkpoint.artifact_inputs(ROOT, native))

    def test_smoke_flags_are_available_without_running_a_full_browser_suite(self):
        result = subprocess.run([sys.executable, str(ROOT / "tools/checkpoint.py"), "plan", "--help"],
                                cwd=ROOT, capture_output=True, text=True)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertIn("--wasm-smoke", result.stdout)

    def test_removed_markdown_still_selects_static_validation(self):
        selected = checkpoint.check_plan(ROOT, ["docs/__checkpoint_deleted__.md"])
        static = next(item for item in selected if item["name"] == "local-links-and-formats")
        self.assertEqual(static["command"][-1], "docs/__checkpoint_deleted__.md")

    def test_openspec_metadata_skills_and_wrapper_select_document_checks_only(self):
        for path in ("openspec/config.yaml", "openspec/changes/fix/.openspec.yaml",
                     "openspec/specs/script-inspection/spec.md", "tools/openspec.py",
                     ".agents/skills/openspec-apply-change/SKILL.md"):
            with self.subTest(path=path):
                plan = checkpoint.check_plan(ROOT, [path])
                names = {item["name"] for item in plan}
                self.assertLessEqual({"openspec-validation", "openspec-archive-tasks"}, names)
                self.assertFalse({"rust-tests", "native-build", "wasm-build", "web-tests"} & names)
                for item in plan:
                    if item["name"].startswith("openspec-"):
                        self.assertEqual(item["command"][-2:], ["--concurrency", "4"])

    def test_rust_does_not_run_unrelated_tooling_tests_and_full_plan_covers_scoped_plan(self):
        path = "crates/content/src/characters/mint/kit.rs"
        scoped = checkpoint.check_plan(ROOT, [path])
        self.assertNotIn("python-tests", {item["name"] for item in scoped})
        architecture = next(item for item in scoped if item["name"] == "rust-architecture")
        self.assertEqual(architecture["command"], ["python", "tools/python_tests.py",
                                                    "--pattern", "test_architecture.py"])
        self.assertNotIn("rust-architecture", self.names("web/src/App.tsx"))
        combined = self.names(path, "tools/checkpoint.py")
        self.assertIn("python-tests", combined)
        self.assertNotIn("rust-architecture", combined)
        full = checkpoint.full_check_plan(ROOT, [path])
        completed = [{**item, "exit_code": 0} for item in full]
        self.assertIn("python-tests", {item["name"] for item in full})
        self.assertTrue(all(any(checkpoint.covers_check(value, item) for value in completed) for item in scoped))
        failed_python = next(item for item in full if item["name"] == "python-tests") | {"exit_code": 1}
        self.assertFalse(checkpoint.covers_check(failed_python, architecture))
        rust = next(item for item in scoped if item["name"] == "rust-tests")
        incomplete = {**rust, "command": rust["command"][:-2], "exit_code": 0}
        self.assertFalse(checkpoint.covers_check(incomplete, rust))

    def test_dependency_scopes_keep_unknown_checks_uncached_and_include_new_paths(self):
        files = {name: {"sha256": name} for name in ("crates/core/src/lib.rs", "web/src/App.tsx",
                 "crates/cli/src/main.rs", "crates/wasm/src/lib.rs", ".cargo/config.toml", "tools/wasm_bindings.py",
                 "docs/NTE_DSL.md", "data/package.json", "crates/research/tests/fixtures/source-mean-overflow.json", "presets/research/recommended-gear.csv", "README.md", "tools/checkpoint.py", "tools/browser_distribution.py", "tools/studio_teams.mts",
                 "tools/native_distribution.py", "tools/studio_build.py", "tools/pages_deploy.py",
                 ".github/workflows/deploy-pages.yml", "LICENSE", "licenses/pcg32-NOTICE.txt")}
        runtime = checkpoint.check_inputs(checkpoint.check("rust-tests", ["python"]), files)
        self.assertIn("crates/core/src/lib.rs", runtime)
        self.assertIn("data/package.json", runtime)
        self.assertIn("crates/research/tests/fixtures/source-mean-overflow.json", runtime)
        self.assertIn("presets/research/recommended-gear.csv", runtime)
        self.assertNotIn("web/src/App.tsx", runtime)
        self.assertNotIn("README.md", runtime)
        browser = checkpoint.check_inputs(checkpoint.check("web-types", ["node"]), files)
        self.assertIn("tools/studio_teams.mts", browser)
        self.assertIn("tools/studio_teams.mts", checkpoint.check_inputs(checkpoint.check("web-tests", ["node"]), files))
        self.assertIn("web/src/App.tsx", browser)
        self.assertIn("tools/studio_build.py", browser)
        self.assertNotIn("crates/core/src/lib.rs", browser)
        execution = checkpoint.check_inputs(checkpoint.check("web-tests", ["node"]), files)
        for path in ("docs/NTE_DSL.md", "tools/browser_distribution.py", "tools/native_distribution.py", "tools/studio_build.py", "LICENSE",
                     "licenses/pcg32-NOTICE.txt"):
            self.assertIn(path, execution)
        tooling = checkpoint.check_inputs(checkpoint.check("python-tests", ["python"]), files)
        for path in (".github/workflows/deploy-pages.yml", "tools/pages_deploy.py", "tools/studio_build.py"):
            before = checkpoint.check_key(ROOT, checkpoint.check("python-tests", ["python"]), files)
            changed = {**files, path: {"sha256": "changed"}}
            self.assertIn(path, tooling)
            self.assertNotEqual(checkpoint.check_key(ROOT, checkpoint.check("python-tests", ["python"]), changed), before)
        for name in ("extra-0", "custom", "local-links-and-formats"):
            self.assertIsNone(checkpoint.check_inputs(checkpoint.check(name, ["python"]), files))
        native = checkpoint.check_inputs(checkpoint.check("native-build", ["python"]), files)
        self.assertIn("crates/core/src/lib.rs", native)
        self.assertNotIn("web/src/App.tsx", native)
        wasm = checkpoint.check_inputs(checkpoint.check("wasm-build", ["python"]), files)
        self.assertIn("crates/core/src/lib.rs", wasm)
        self.assertNotIn("README.md", wasm)
        for inputs in (native, wasm, runtime, checkpoint.package_test_inputs(ROOT, "ntesim-core", files)):
            self.assertIn(".cargo/config.toml", inputs)
        self.assertIn("crates/cli/src/main.rs", wasm)
        self.assertIn("crates/wasm/src/lib.rs", native)
        self.assertIn("tools/wasm_bindings.py", wasm)
        self.assertNotIn("tools/wasm_bindings.py", native)

    def test_granular_package_upstream_closures_and_inputs(self):
        _, edges = checkpoint.package_graph(ROOT)
        core_closure = checkpoint.crate_upstream_closure(edges, "ntesim-core")
        self.assertEqual(core_closure, {"ntesim-contracts", "ntesim-core"})
        content_closure = checkpoint.crate_upstream_closure(edges, "ntesim-content")
        self.assertEqual(content_closure, {"ntesim-contracts", "ntesim-core", "ntesim-data", "ntesim-content"})
        self.assertNotIn("ntesim-research", content_closure)
        self.assertNotIn("ntesim-cli", content_closure)
        self.assertNotIn("ntesim-wasm", content_closure)

        files = {
            "crates/contracts/src/lib.rs": {"sha256": "1"},
            "crates/core/src/lib.rs": {"sha256": "2"},
            "crates/data/src/lib.rs": {"sha256": "3"},
            "crates/content/src/lib.rs": {"sha256": "4"},
            "crates/research/src/lib.rs": {"sha256": "5"},
            "crates/cli/src/main.rs": {"sha256": "6"},
            "Cargo.toml": {"sha256": "7"},
        }
        content_inputs = checkpoint.package_test_inputs(ROOT, "ntesim-content", files)
        self.assertIn("crates/content/src/lib.rs", content_inputs)
        self.assertIn("crates/core/src/lib.rs", content_inputs)
        self.assertIn("crates/contracts/src/lib.rs", content_inputs)
        self.assertNotIn("crates/research/src/lib.rs", content_inputs)
        self.assertNotIn("crates/cli/src/main.rs", content_inputs)

    def test_parity_edits_do_not_invalidate_rust_checks_but_do_invalidate_parity(self):
        files = {path: {} for path in ("crates/core/src/lib.rs", "tools/verify_wasm_parity.py", "tools/cargo.py")}
        for name in ("rust-tests", "rust-quality"):
            inputs = checkpoint.check_inputs(checkpoint.check(name, ["python"]), files)
            self.assertNotIn("tools/verify_wasm_parity.py", inputs)
            self.assertIn("tools/cargo.py", inputs)
        inputs = checkpoint.check_inputs(checkpoint.check("native-wasm-parity", ["python"]), files)
        self.assertIn("tools/verify_wasm_parity.py", inputs)
        browser = checkpoint.check_inputs(checkpoint.check("web-tests", ["node"]), files)
        self.assertNotIn("tools/verify_wasm_parity.py", browser)
        self.assertIn("crates/core/src/lib.rs", browser)


if __name__ == "__main__":
    unittest.main()
