from io import StringIO
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import checkpoint
from verification_workspace import temporary_directory


class CheckpointTests(unittest.TestCase):
    def setUp(self):
        self.workspace = temporary_directory(prefix="checkpoint space-")
        self.root = Path(self.workspace.__enter__())
        self.addCleanup(self.workspace.__exit__, None, None, None)
        self.addCleanup(self.make_fixture_objects_writable)
        (self.root / "tools").mkdir()
        for name in ("checkpoint.py", "cargo_workspace.py", "tool_output.py", "cpu_limit.py", "file_checks.py", "source_matches.py"):
            shutil.copyfile(ROOT / "tools" / name, self.root / "tools" / name)
        (self.root / ".githooks").mkdir()
        shutil.copyfile(ROOT / ".githooks/pre-commit", self.root / ".githooks/pre-commit")
        (self.root / ".githooks/pre-commit").chmod(0o755)
        checkpoint.prepare_hook(self.root)
        (self.root / ".gitignore").write_text("cache/\n.cache/\ntarget/\n__pycache__/\n", encoding="utf-8")
        (self.root / ".gitattributes").write_text("*.md text eol=lf\n", encoding="utf-8")
        (self.root / "README.md").write_text("# Baseline\n", encoding="utf-8")
        self.git("init", "-q")
        self.git("add", ".")
        self.git("-c", "core.hooksPath=cache/no-hooks", "commit", "-qm", "Create fixture")

    def test_renamed_target_dependency_affects_both_package_selection_and_inputs(self):
        for name in ("adapter", "engine"):
            directory = self.root / "crates" / name
            directory.mkdir(parents=True)
            manifest = f'[package]\nname = "{name}"\n'
            if name == "adapter":
                manifest += '[target."cfg(unix)".dependencies]\nlocal = { package = "engine", path = "../engine" }\n'
            (directory / "Cargo.toml").write_text(manifest, encoding="utf-8")
        source = "crates/engine/src/lib.rs"
        checks = checkpoint.check_plan(self.root, [source])
        selected = next(item for item in checks if item["name"] == "rust-tests")
        self.assertIn("adapter", selected["command"])
        self.assertIn(source, checkpoint.package_test_inputs(self.root, "adapter", {source: {}}))

    def make_fixture_objects_writable(self):
        if os.name == "nt":
            for path in (self.root / ".git/objects").rglob("*"):
                if path.is_file():
                    self.assertTrue(path.resolve().is_relative_to(self.root.resolve()))
                    path.chmod(path.stat().st_mode | stat.S_IWRITE)

    def git(self, *args, success=True):
        result = subprocess.run(["git", "-C", str(self.root), "-c", "user.name=Checkpoint Test",
                                 "-c", "user.email=checkpoint@example.invalid", "-c", "core.hooksPath=cache/checkpoint/hooks",
                                 *args], capture_output=True, text=True, encoding="utf-8",
                                env=os.environ.copy())
        if success:
            self.assertEqual(result.returncode, 0, result.stderr)
        return result

    def change_readme(self, text="# Changed\n"):
        (self.root / "README.md").write_text(text, encoding="utf-8")

    def test_privacy_boundary_rejects_host_paths_proxies_and_tokens_without_echoing_values(self):
        values = [str(self.root / "private-input.json"),
                  "/".join(("", "home", "example-person", "private-input")),
                  "sk-" + "x" * 32,
                  'API_KEY="' + 'x' * 32 + '"',
                  "HTTPS_PROXY=http://" + "127.0.0.1" + ":9999",
                  "HTTP_PROXY=https://" + "proxy.example.test" + ":9999"]
        for value in values:
            with self.subTest(category=values.index(value)):
                self.change_readme(value)
                result = self.run_cli("privacy")
                self.assertNotEqual(result.returncode, 0)
                self.assertIn("README.md:1:", result.stderr)
                self.assertNotIn(value, result.stderr)
        self.change_readme("# Portable\nPublic attribution: Example Contributor\n")
        (self.root / 'tests').mkdir()
        fixture = self.root / 'tests/paths.py'
        fixture.write_text('path = ' + repr('C:' + '/secret'), encoding='utf-8')
        self.assertEqual(self.run_cli('privacy').returncode, 0)

    def test_privacy_boundary_rejects_forced_tracked_ignored_configuration(self):
        ignore = self.root / '.gitignore'
        ignore.write_text(ignore.read_text() + '.local/\n.env*\n.venv/\n')
        for name in ('.local/.env', '.env.private', '.venv/config'):
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text('PRIVATE=do-not-print', encoding='utf-8')
            self.assertEqual(self.run_cli('privacy').returncode, 0)
            self.git('add', '-f', name)
            result = self.run_cli('privacy')
            self.assertNotEqual(result.returncode, 0)
            self.assertIn('private configuration', result.stderr)
            self.assertNotIn('do-not-print', result.stderr)
            self.git('rm', '--cached', '-f', name)

    def test_privacy_boundary_is_always_selected_and_never_cached(self):
        for changed in ([], ['README.md'], ['tools/checkpoint.py'], ['crates/core/src/lib.rs']):
            plan = checkpoint.check_plan(ROOT, changed)
            item = next(item for item in plan if item['name'] == 'repository-privacy')
            self.assertEqual(item['command'], ['python', 'tools/checkpoint.py', 'privacy'])
            self.assertIsNone(checkpoint.check_inputs(item, {'README.md': {}}))

    def run_cli(self, *args):
        return subprocess.run([sys.executable, str(self.root / "tools/checkpoint.py"), *args],
                              cwd=self.root, capture_output=True, text=True, encoding="utf-8",
                              env=os.environ.copy())

    def test_git_preserves_empty_config_environment_value(self):
        index = int(os.environ.get("GIT_CONFIG_COUNT", "0"))
        with patch.dict(os.environ, {
            "GIT_CONFIG_COUNT": str(index + 1),
            f"GIT_CONFIG_KEY_{index}": "checkpoint.testValue",
            f"GIT_CONFIG_VALUE_{index}": "",
        }):
            self.assertEqual(checkpoint.git(self.root, "config", "--get", "checkpoint.testValue"), b"\n")

    def test_real_precommit_rejects_missing_receipt_then_accepts_checked_tree(self):
        self.change_readme()
        self.git("add", "README.md")
        rejected = self.git("commit", "-qm", "Unchecked change", success=False)
        self.assertNotEqual(rejected.returncode, 0)
        self.assertIn("no successful checkpoint receipt", rejected.stderr)
        checked = self.run_cli("run")
        self.assertEqual((checked.returncode, checked.stdout, checked.stderr), (0, "", ""))
        self.git("commit", "-qm", "Checked change")

    def test_cached_batch_artifact_is_separate_from_tracked_curated_inputs(self):
        curated = self.root / 'reviews/curated.csv'
        curated.parent.mkdir()
        curated.write_bytes(b'consumed,fixture\n')
        self.git('add', 'reviews/curated.csv')
        before = checkpoint.worktree_files(self.root)
        item = checkpoint.check('native-wasm-parity', ['python'])
        artifacts = checkpoint.artifact_inputs(self.root, item)
        cached = self.root / 'cache/reviews/q10-research-batch/pilot-request.json'
        cached.parent.mkdir(parents=True)
        cached.write_bytes(b'{"current":true}')
        self.assertEqual(checkpoint.worktree_files(self.root), before)
        self.assertIn('reviews/curated.csv', checkpoint.check_inputs(item, before))
        self.assertNotEqual(checkpoint.artifact_inputs(self.root, item), artifacts)

    def test_installation_is_persistent_idempotent_and_preserves_custom_hooks(self):
        checkpoint.install_hook(self.root)
        hook = self.root / ".git/hooks/pre-commit"
        first = hook.read_bytes()
        self.assertTrue(first.startswith(f"#!{Path(sys.executable).as_posix()}\n".encode()))
        checkpoint.install_hook(self.root)
        self.assertEqual(hook.read_bytes(), first)
        hook.write_text("custom hook", encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "existing pre-commit"):
            checkpoint.install_hook(self.root)
        self.assertEqual(hook.read_text(encoding="utf-8"), "custom hook")
        self.git("config", "--local", "core.hooksPath", "custom-hooks")
        with self.assertRaisesRegex(ValueError, "existing core.hooksPath"):
            checkpoint.install_hook(self.root)

    def test_run_checkpoint_automatically_installs_missing_hook(self):
        hook = self.root / ".git/hooks/pre-commit"
        self.assertFalse(hook.exists())
        self.change_readme()
        self.assertEqual(self.run_cli("run").returncode, 0)
        self.assertTrue(hook.is_file())
        self.assertTrue(hook.read_bytes().startswith(f"#!{Path(sys.executable).as_posix()}\n".encode()))

    def test_ensure_hook_skips_when_core_hooks_path_configured(self):
        self.git("config", "--local", "core.hooksPath", "custom-hooks")
        checkpoint.ensure_hook(self.root)
        hook = self.root / ".git/hooks/pre-commit"
        self.assertFalse(hook.exists())

    def test_stale_worktree_and_new_head_cannot_reuse_receipt(self):
        self.change_readme()
        self.assertEqual(self.run_cli("run").returncode, 0)
        self.git("add", "README.md")
        self.change_readme("# Changed again\n")
        self.git("add", "README.md")
        with self.assertRaisesRegex(ValueError, "inputs changed"):
            checkpoint.verify_checkpoint(self.root)
        self.assertEqual(self.run_cli("run").returncode, 0)
        self.git("commit", "-qm", "Checked change")
        self.change_readme("# Next change\n")
        self.git("add", "README.md")
        with self.assertRaisesRegex(ValueError, "another revision"):
            checkpoint.verify_checkpoint(self.root)

    def test_partial_staging_and_untracked_dependency_are_rejected_without_touching_edits(self):
        self.change_readme()
        other = self.root / "notes space é.md"
        other.write_text("# Extra dependency\n", encoding="utf-8")
        self.git("add", "README.md")
        self.assertEqual(self.run_cli("run").returncode, 0)
        with self.assertRaisesRegex(ValueError, "staged tree differs"):
            checkpoint.verify_checkpoint(self.root)
        self.assertEqual(other.read_text(encoding="utf-8"), "# Extra dependency\n")
        self.git("add", other.name)
        checkpoint.verify_checkpoint(self.root)
        self.change_readme("# Unstaged edit\n")
        self.assertEqual(self.run_cli("run").returncode, 0)
        with self.assertRaisesRegex(ValueError, "staged tree differs"):
            checkpoint.verify_checkpoint(self.root)

    def test_failed_rerun_removes_success_and_preserves_exit_two(self):
        self.change_readme()
        self.git("add", "README.md")
        self.assertEqual(self.run_cli("run").returncode, 0)
        extras = self.root / "cache/extra-checks.json"
        extras.write_text(json.dumps([[sys.executable, "-c", "import sys; sys.exit(2)"]]), encoding="utf-8")
        failed = self.run_cli("run", "--extra-checks", str(extras))
        self.assertEqual(failed.returncode, 2, failed.stderr)
        self.assertFalse(checkpoint.receipt_path(self.root).exists())
        with self.assertRaisesRegex(ValueError, "no successful"):
            checkpoint.verify_checkpoint(self.root)
        self.assertEqual(self.run_cli("run").returncode, 0)
        extras.write_text("invalid JSON", encoding="utf-8")
        self.assertNotEqual(self.run_cli("run", "--extra-checks", str(extras)).returncode, 0)
        self.assertFalse(checkpoint.receipt_path(self.root).exists())

    def test_timings_record_every_check_and_failure_without_changing_receipt_contract(self):
        self.change_readme()
        checks = [checkpoint.check("first", ["python", "first.py"]),
                  checkpoint.check("second", ["python", "second.py"])]
        for status in (0, 2):
            with self.subTest(status=status), \
                 patch.object(checkpoint, "check_plan", return_value=checks), \
                 patch.object(checkpoint.time, "perf_counter", side_effect=[0, 1, 3, 4, 7, 8]):
                executed = []
                def execute(command, **kwargs):
                    executed.append(command)
                    return status if len(executed) == 2 else 0
                self.assertEqual(checkpoint.run_checkpoint(self.root, execute=execute, fresh=True), status)
                timing = json.loads(checkpoint.receipt_path(self.root).with_name("timings.json").read_text())
                self.assertEqual(timing["seconds"], 8)
                self.assertEqual(timing["checks"], [
                    {"name": "first", "seconds": 2, "exit_code": 0},
                    {"name": "second", "seconds": 3, "exit_code": status},
                ])
                self.assertEqual(checkpoint.receipt_path(self.root).exists(), status == 0)
                if status == 0:
                    self.git("add", "README.md")
                    checkpoint.verify_checkpoint(self.root)

    def test_edits_during_checks_and_missing_required_checks_are_rejected(self):
        self.change_readme()
        def mutate(command, **kwargs):
            self.change_readme("# Concurrent edit\n")
            return 0
        with self.assertRaisesRegex(ValueError, "inputs changed during"):
            checkpoint.run_checkpoint(self.root, execute=mutate)
        self.assertFalse(checkpoint.receipt_path(self.root).exists())
        self.assertEqual(self.run_cli("run").returncode, 0)
        self.git("add", "README.md")
        receipt = checkpoint.receipt_path(self.root)
        saved = json.loads(receipt.read_text())
        saved["checks"] = []
        receipt.write_text(json.dumps(saved), encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "required checks are missing"):
            checkpoint.verify_checkpoint(self.root)

    def test_deleted_file_and_crlf_staging_use_git_content_identity(self):
        note = self.root / "old.md"
        note.write_text("# Old\n", encoding="utf-8")
        self.git("add", "old.md")
        self.assertEqual(self.run_cli("run").returncode, 0)
        self.git("commit", "-qm", "Add note")
        note.unlink()
        (self.root / "README.md").write_bytes(b"# Windows text\r\n")
        self.assertEqual(self.run_cli("run").returncode, 0)
        self.git("add", "-A")
        checkpoint.verify_checkpoint(self.root)

    def test_links_anchors_and_structured_files_fail_closed(self):
        cases = ["[broken](missing.md)", "[broken](README.md#missing)",
                 "[broken](#fake)\n\n```md\n# Fake\n```\n"]
        for text in cases:
            with self.subTest(text=text):
                self.change_readme(text)
                with self.assertRaisesRegex(ValueError, "missing local"):
                    checkpoint.static_checks(self.root, ["README.md"])
        self.change_readme('# Heading\n\n[ok](#heading) [external](https://example.invalid/page)\n')
        checkpoint.static_checks(self.root, ["README.md"])
        (self.root / "bad.json").write_text("invalid", encoding="utf-8")
        with self.assertRaises(ValueError):
            checkpoint.static_checks(self.root, ["bad.json"])
        with self.assertRaisesRegex(ValueError, "classify new"):
            checkpoint.check_plan(self.root, ["unknown.config"])
        new_config = self.root / "configs/new.json"
        new_config.parent.mkdir()
        new_config.write_text("{}", encoding="utf-8")
        with self.assertRaisesRegex(ValueError, "classify new"):
            checkpoint.check_plan(self.root, ["configs/new.json"])

    def test_only_new_source_copies_are_advisory(self):
        helper = "def clamp(value, limit):\n    result = min(value, limit)\n    return max(0, result)\n"
        for name in ("owner.py", "existing.py", "moved.py"):
            (self.root / "tools" / name).write_text(helper, encoding="utf-8")
        self.git("add", ".")
        checkpoint.run_checkpoint(self.root, execute=lambda *a, **k: 0)
        self.git("commit", "-qm", "Add existing helpers")

        (self.root / "tools/moved.py").rename(self.root / "new-place.py")
        (self.root / "tools/existing.py").write_text(helper.replace(" = ", "="), encoding="utf-8")
        (self.root / "different.py").write_text(helper.replace("max(0, result)", "result + limit"), encoding="utf-8")
        generated = self.root / "web/src/generated"
        generated.mkdir(parents=True)
        (generated / "copy.py").write_text(helper, encoding="utf-8")
        check = checkpoint.check("example", ["example"])
        with patch.object(checkpoint, "check_plan", return_value=[check]), patch("sys.stderr", new_callable=StringIO) as log:
            self.assertEqual(checkpoint.run_checkpoint(self.root, execute=lambda *a, **k: 0), 0)
            self.assertEqual(log.getvalue(), "")
            (self.root / "copy.py").write_text(helper.replace("result", "local"), encoding="utf-8")
            js = "function total(rows) { const costs = rows.map(x => x.price); return costs.reduce((a,b) => a+b); }"
            for name in ("a.ts", "b.ts"):
                (self.root / name).write_text(js, encoding="utf-8")
            for status in (0, 7):
                log.seek(0)
                log.truncate()
                actual = checkpoint.run_checkpoint(self.root, execute=lambda *a, **k: status, fresh=True)
                self.assertEqual(actual, status)
                self.assertEqual(checkpoint.receipt_path(self.root).exists(), status == 0)
                messages = log.getvalue()
                self.assertEqual(messages.count("Possible duplicate"), 2, messages)
                self.assertIn("identical tokens): b.ts:1-1 and a.ts:1-1", messages)
                self.assertIn("same structure after renaming): copy.py:1-3 and ", messages)
                self.assertNotIn("different.py", messages)

    def test_rust_advisory_skips_declarations_data_and_forwarders(self):
        examples = [
            "fn validate(&self, req: &Request, input: Input) -> Result<bool, String> "
            "{ super::secondary::validate_input(req, input) }",
            "fn validate(&self, req: &Request, input: Input) -> Result<bool, String> { "
            "if super::secondary::validate_input(req, input)? { return Ok(true); } Ok(input == Input::Jump) }",
            "fn on_hit(&self, ctx: &mut Context) -> Result<(), String> { super::skill::on_hit(ctx)?; Ok(()) }",
            "fn support(&self) -> Option<&'static Support> { Some(&super::SUPPORT) }",
            'fn energy(&self) -> HitEnergy { HitEnergy { abilities: &["skill"], ..Default::default() } }',
            "trait Kit { fn validate(&self, input: Input) -> Result<bool, String>; fn ready() -> bool { 1 > 0 } }",
            "".join(f"pub(crate) mod part{i};" for i in range(15)),
            "".join(f"pub(crate) const ID{i}: usize = {i};" for i in range(10)),
        ]
        for source in examples:
            with self.subTest(source=source):
                self.assertEqual(list(checkpoint.new_matches(
                    [("a/kit.rs", source), ("b/kit.rs", source)], [], [])), [])

    def test_rust_advisory_keeps_state_changes_and_composed_calls(self):
        for body in [
            "if super::secondary::validate_input(ctx)? { ctx.ready = true; } Ok(())",
            "super::prepare(ctx)?; super::commit(ctx)",
        ]:
            with self.subTest(body=body):
                source = f"fn apply(ctx: &mut Context) -> Result<(), String> {{ {body} }}"
                self.assertEqual(list(checkpoint.new_matches([("b.rs", source)], [], [("a.rs", source)])),
                                 [(("b.rs", 1, 1), ("a.rs", 1, 1), "identical tokens")])

    def test_rust_advisory_preserves_fields_and_paths_but_finds_renamed_validation(self):
        source = """fn validate_input(request: &Request, input: Input) -> Result<bool, String> {
    if input != Input::Dash { return Ok(false); }
    if request.combat_stamina.is_none() { return Err("Missing stamina".into()); }
    Ok(true)
}"""
        owner = [("a/secondary.rs", source)]
        renamed = source.replace("request", "req").replace("Missing stamina", "Stamina required")
        for old, new in [("combat_stamina", "power"), ("Dash", "Jump"), ("is_none", "is_some")]:
            with self.subTest(name=old):
                changed = [("b/secondary.rs", renamed.replace(old, new))]
                self.assertEqual(list(checkpoint.new_matches(changed, [], owner)), [])
        self.assertEqual(list(checkpoint.new_matches([("b/secondary.rs", renamed)], [], owner)),
                         [(("b/secondary.rs", 1, 5), ("a/secondary.rs", 1, 5), "same structure after renaming")])

    def test_new_copy_in_changed_owner_reports_only_added_span(self):
        helper = "fn sum(a: u64, b: u64) -> u64 { a.checked_add(b).unwrap() }\n"
        previous = [("a.rs", helper)]
        changed = [("a.rs", helper + helper.replace("sum", "second"))]
        self.assertEqual(list(checkpoint.new_matches(changed, previous, [("b.rs", helper)])),
                         [(("a.rs", 2, 2), ("a.rs", 1, 1), "same structure after renaming")])

    def test_advisory_distinguishes_a_third_copy_from_a_move(self):
        definition = "fn sum(a: u64, b: u64) -> u64 { a.checked_add(b).unwrap() }"
        owners = [("a.rs", definition), ("b.rs", definition)]
        copy = [("third.rs", definition)]
        self.assertEqual(list(checkpoint.new_matches(copy, [], owners)),
                         [(("third.rs", 1, 1), ("a.rs", 1, 1), "identical tokens")])
        self.assertEqual(list(checkpoint.new_matches(copy, owners[:1], owners[1:])), [])
        self.assertEqual(list(checkpoint.new_matches(owners, owners, [])), [])

    def test_large_advisory_keeps_all_ranges_in_the_reported_log(self):
        names = {f"copy{i:02}.rs": {} for i in range(13)}
        for name in names:
            (self.root / name).write_text("fn product(a: u64, b: u64) -> u64 { a * b }", encoding="utf-8")
        with patch("sys.stderr", new_callable=StringIO) as log:
            checkpoint.advise_source_matches(self.root, {}, names, names)
        output = log.getvalue()
        self.assertIn("All 12 possible duplicates", output)
        path = self.root / output.strip().split(": ")[-1]
        messages = path.read_text(encoding="utf-8").splitlines()
        self.assertEqual(len(messages), 12)
        self.assertIn("copy12.rs:1-1 and copy00.rs:1-1", messages[-1])

    def test_file_checkers_share_parsing_and_keep_error_policies(self):
        import ntetool
        self.change_readme("# A B\n# A B\n[self](#a-b-1)\n~~~\n[ignored](missing.md)\n~~~\n")
        checkpoint.check_links(self.root)
        self.assertEqual(ntetool.check_markdown_links(self.root), [])
        self.change_readme("[missing](gone.md)\n[broken](#no)\n")
        errors = ntetool.check_markdown_links(self.root, ["README.md", "gone.md"])
        self.assertEqual(len(errors), 2)
        with self.assertRaises(ValueError) as raised:
            checkpoint.check_links(self.root, ["gone.md", "README.md"])
        self.assertEqual(str(raised.exception), "\n".join(errors))
        with self.assertRaises(ValueError) as first:
            checkpoint.static_checks(self.root, ["gone.md"])
        self.assertEqual(str(first.exception), errors[0])
        (self.root / "bad.toml").write_text("a =", encoding="utf-8")
        with self.assertRaises(ValueError) as syntax:
            checkpoint.syntax_checks(self.root, ["bad.toml", "gone.toml"])
        self.assertEqual(ntetool.check_file_syntax(self.root, ["bad.toml", "gone.toml"]),
                         [f"bad.toml: syntax error: {syntax.exception}"])

    def test_deleted_markdown_checks_inbound_links(self):
        self.change_readme("[gone](docs/removed.md)\n")
        with self.assertRaisesRegex(ValueError, "missing local link target"):
            checkpoint.static_checks(self.root, ["docs/removed.md"])

    def test_syntax_checks_and_check_links_subcommands(self):
        valid_json = self.root / "valid.json"
        valid_json.write_text('{"key": "value"}', encoding="utf-8")
        valid_toml = self.root / "valid.toml"
        valid_toml.write_text('key = "value"\n', encoding="utf-8")
        checkpoint.syntax_checks(self.root, ["valid.json", "valid.toml"])

        bad_json = self.root / "broken.json"
        bad_json.write_text("{broken", encoding="utf-8")
        with self.assertRaises(ValueError):
            checkpoint.syntax_checks(self.root, ["broken.json"])

        self.change_readme("# Valid Header\n\n[self](#valid-header)\n")
        checkpoint.check_links(self.root, ["README.md"])

        self.change_readme("[broken](missing_file.md)\n")
        with self.assertRaisesRegex(ValueError, "missing local link target"):
            checkpoint.check_links(self.root, ["README.md"])

        # Structured-syntax check selection
        cfg = self.root / "tools/quality/test.json"
        cfg.parent.mkdir(parents=True, exist_ok=True)
        cfg.write_text('{"key": "value"}', encoding="utf-8")
        plan = checkpoint.check_plan(self.root, ["tools/quality/test.json"])
        names = {item["name"] for item in plan}
        self.assertIn("structured-syntax", names)
        self.assertNotIn("local-links-and-formats", names)

    def test_rerun_reuses_checks_across_docs_and_commit_but_invalidates_changed_dependencies(self):
        source = self.root / "crates/core/src/lib.rs"
        source.parent.mkdir(parents=True)
        source.write_text("original", encoding="utf-8")
        checked = checkpoint.check("rust-tests", ["python", "sentinel.py"])
        calls = []
        def execute(command, **kwargs):
            calls.append(command)
            return 0
        with patch.object(checkpoint, "check_plan", return_value=[checked]):
            self.assertEqual(checkpoint.run_checkpoint(self.root, execute=execute), 0)
            self.change_readme()
            self.assertEqual(checkpoint.run_checkpoint(self.root, execute=execute), 0)
            self.assertEqual(len(calls), 1)
            timing = json.loads(checkpoint.receipt_path(self.root).with_name("timings.json").read_text())
            self.assertTrue(timing["checks"][0]["reused"])
            self.git("add", "-A")
            checkpoint.verify_checkpoint(self.root)
            self.git("-c", "core.hooksPath=cache/no-hooks", "commit", "-qm", "Checked fixture")
            self.change_readme("# Another doc\n")
            self.assertEqual(checkpoint.run_checkpoint(self.root, execute=execute), 0)
            self.assertEqual(len(calls), 1)
            for change in ("changed", None, "new"):
                if change is None:
                    source.unlink()
                else:
                    source.write_text(change, encoding="utf-8")
                self.assertEqual(checkpoint.run_checkpoint(self.root, execute=execute), 0)
            self.assertEqual(len(calls), 4)
            self.assertEqual(checkpoint.run_checkpoint(self.root, execute=execute, fresh=True), 0)
            self.assertEqual(len(calls), 5)

    def test_failed_check_reruns_while_prior_success_survives(self):
        self.change_readme()
        checks = [checkpoint.check("python-tests", ["python", "passing.py"]),
                  checkpoint.check("web-types", ["python", "failing.py"])]
        calls = []
        def execute(command, **kwargs):
            calls.append(command[-1])
            return 2 if command[-1] == "failing.py" else 0
        with patch.object(checkpoint, "check_plan", return_value=checks):
            for _ in range(2):
                self.assertEqual(checkpoint.run_checkpoint(self.root, execute=execute), 2)
                self.assertFalse(checkpoint.receipt_path(self.root).exists())
            self.assertEqual(calls, ["passing.py", "failing.py", "failing.py"])
            self.assertEqual(checkpoint.run_checkpoint(self.root, execute=lambda *a, **kw: 0), 0)
            self.assertEqual(checkpoint.run_checkpoint(self.root, execute=execute, fresh=True), 2)
            self.assertFalse(checkpoint.receipt_path(self.root).exists())
            self.assertEqual(checkpoint.run_checkpoint(self.root, execute=execute), 2)
            self.assertEqual(calls[-3:], ["passing.py", "failing.py", "failing.py"])

    def test_extra_checks_run_even_when_ignored_external_dependencies_change(self):
        self.change_readme()
        counter = self.root / "cache/counter.txt"
        script = self.root / "cache/extra.py"
        script.write_text("from pathlib import Path\np=Path('cache/counter.txt')\n"
                          "p.write_text(p.read_text()+'x' if p.exists() else 'x')\n", encoding="utf-8")
        extras = self.root / "cache/extra-checks.json"
        extras.write_text(json.dumps([["python", str(script)]]), encoding="utf-8")
        for _ in range(2):
            result = self.run_cli("run", "--extra-checks", str(extras))
            self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(counter.read_text(), "xx")
        script.write_text("import sys\nsys.exit(2)\n", encoding="utf-8")
        self.assertEqual(self.run_cli("run", "--extra-checks", str(extras)).returncode, 2)
        self.assertFalse(checkpoint.receipt_path(self.root).exists())

    def test_cache_changes_command_environment_artifact_and_corrupt_or_missing_cache(self):
        self.change_readme()
        checked = checkpoint.check("native-wasm-parity", ["python", "parity.py"])
        native = self.root / ("target/debug/ntesim.exe" if os.name == "nt" else "target/debug/ntesim")
        native.parent.mkdir(parents=True)
        native.write_bytes(b"first")
        calls = []
        def execute(command, **kwargs):
            calls.append(command)
            return 0
        with patch.object(checkpoint, "check_plan", return_value=[checked]):
            checkpoint.run_checkpoint(self.root, execute=execute)
            checkpoint.run_checkpoint(self.root, execute=execute)
            self.assertEqual(len(calls), 1)
            with patch.dict(os.environ, {"NTESIM_TOOL_VERBOSE": "1"}):
                checkpoint.run_checkpoint(self.root, execute=execute)
            self.assertEqual(len(calls), 1)
            native.write_bytes(b"second")
            checkpoint.run_checkpoint(self.root, execute=execute)
            native.unlink()
            checkpoint.run_checkpoint(self.root, execute=execute)
            checked["command"].append("--new")
            checkpoint.run_checkpoint(self.root, execute=execute)
            with patch.dict(os.environ, {"NTESIM_TEST_STRESS": "1"}):
                checkpoint.run_checkpoint(self.root, execute=execute)
            checked["env"]["MODE"] = "new"
            checkpoint.run_checkpoint(self.root, execute=execute)
            cache = checkpoint.receipt_path(self.root).with_name("successes.json")
            cache.write_text("not JSON", encoding="utf-8")
            checkpoint.run_checkpoint(self.root, execute=execute)
            cache.unlink()
            checkpoint.run_checkpoint(self.root, execute=execute)
            self.assertEqual(len(calls), 8)

    def test_mutation_during_checks_cannot_populate_reusable_success(self):
        self.change_readme()
        checked = checkpoint.check("python-tests", ["python", "sentinel.py"])
        def mutate(command, **kwargs):
            self.change_readme("# Mutated\n")
            return 0
        with patch.object(checkpoint, "check_plan", return_value=[checked]):
            with self.assertRaisesRegex(ValueError, "inputs changed during"):
                checkpoint.run_checkpoint(self.root, execute=mutate)
            self.assertEqual(json.loads(checkpoint.receipt_path(self.root).with_name("successes.json").read_text()), {})

    def test_mutation_keeps_independent_success_but_never_authorizes_commit(self):
        self.change_readme()
        source = self.root / "web/src/App.tsx"
        source.parent.mkdir(parents=True)
        source.write_text("initial", encoding="utf-8")
        checks = [checkpoint.check("rust-format", ["python", "format.py"]),
                  checkpoint.check("web-types", ["python", "types.py"])]
        calls = []
        def execute(command, **kwargs):
            calls.append(command[-1])
            if command[-1] == "types.py":
                source.write_text("changed", encoding="utf-8")
            return 0
        with patch.object(checkpoint, "check_plan", return_value=checks):
            with self.assertRaisesRegex(ValueError, "web/src/App.tsx"):
                checkpoint.run_checkpoint(self.root, execute=execute)
            self.assertFalse(checkpoint.receipt_path(self.root).exists())
            self.assertEqual(checkpoint.run_checkpoint(self.root, execute=lambda command, **kw: calls.append(command[-1]) or 0), 0)
        self.assertEqual(calls, ["format.py", "types.py", "types.py"])

    def test_command_sandbox_temp_paths_use_stable_execution_environment_and_reuse(self):
        self.change_readme()
        checked = checkpoint.check("python-tests", ["python", "sentinel.py"])
        calls = []
        def execute(command, **kwargs):
            calls.append(kwargs["env"])
            return 0
        with patch.object(checkpoint, "check_plan", return_value=[checked]):
            for value in ("first-sandbox", "second-sandbox"):
                with patch.dict(os.environ, {"TEMP": value, "TMP": value,
                                             **({"LOCALAPPDATA": value} if os.name == "nt" else {})}):
                    self.assertEqual(checkpoint.run_checkpoint(self.root, execute=execute), 0)
        self.assertEqual(len(calls), 1)
        for key in ("TEMP", "TMP", "LOCALAPPDATA") if os.name == "nt" else ("TEMP", "TMP"):
            path = Path(calls[0][key])
            self.assertTrue(path.is_relative_to(self.root))
            self.assertTrue(path.is_dir())

    def test_granular_package_caching_skips_unchanged_upstream_packages(self):
        self.change_readme()
        source_content = self.root / "crates/content/src/lib.rs"
        source_content.parent.mkdir(parents=True, exist_ok=True)
        source_content.write_text("fn content() {}", encoding="utf-8")
        source_research = self.root / "crates/research/src/lib.rs"
        source_research.parent.mkdir(parents=True, exist_ok=True)
        source_research.write_text("fn research() {}", encoding="utf-8")

        checked = checkpoint.check("rust-tests", ["python", "tools/cargo.py", "test",
                                                  "--locked", "--offline",
                                                  "-p", "ntesim-content",
                                                  "-p", "ntesim-research"])
        calls = []
        def execute(command, **kwargs):
            calls.append(command)
            return 0

        with patch.object(checkpoint, "check_plan", return_value=[checked]):
            # First run: both packages execute sequentially
            self.assertEqual(checkpoint.run_checkpoint(self.root, execute=execute), 0)
            self.assertEqual(len(calls), 2)
            self.assertIn("-p", calls[0])
            self.assertIn("ntesim-content", calls[0])
            self.assertIn("ntesim-research", calls[1])

            # Immediate rerun: fully reused
            self.assertEqual(checkpoint.run_checkpoint(self.root, execute=execute), 0)
            self.assertEqual(len(calls), 2)

            # Change only research: content is skipped, only research runs
            source_research.write_text("fn research_v2() {}", encoding="utf-8")
            self.assertEqual(checkpoint.run_checkpoint(self.root, execute=execute), 0)
            self.assertEqual(len(calls), 3)
            self.assertIn("ntesim-research", calls[2])
            self.assertNotIn("ntesim-content", calls[2])

    def test_game_script_checks_use_present_gameplay_sources_and_follow_native_build(self):
        edited = "presets/studio/team rotation.nte"
        added = "examples/baselines/new.nte"
        deleted = "presets/native/old.nte"
        synthetic = "examples/synthetic-rotation.nte"
        ignored = "presets/studio/scratch.nte"
        for name in (edited, added, deleted, synthetic, ignored):
            path = self.root / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text("test input", encoding="utf-8")
        self.git("add", edited, deleted, synthetic)
        (self.root / deleted).unlink()
        with (self.root / ".gitignore").open("a", encoding="utf-8") as ignore:
            ignore.write(ignored + "\n")

        plan = checkpoint.check_plan(self.root, [edited, deleted, synthetic])
        names = [item["name"] for item in plan]
        self.assertLess(names.index("native-build"), names.index("validate-script:" + edited))
        focused = [item for item in plan if item["name"].startswith("validate-script:")]
        self.assertEqual([item["command"][1:] for item in focused], [["validate-script", edited]])

        compiler = "crates/content/src/dsl/parser/statements.rs"
        for changed, full in (([], True), ([compiler], False)):
            checks = checkpoint.game_script_checks(self.root, changed, full=full)
            self.assertEqual([item["command"][-1] for item in checks], [added, edited])
            self.assertIn(focused[0], checks)
        self.assertEqual(checkpoint.game_script_checks(self.root, [compiler.replace(".rs", "_tests.rs")],
                                                       full=False), [])

    def test_native_build_caching_and_artifact_invalidation(self):
        self.change_readme()
        native = self.root / ("target/debug/ntesim.exe" if os.name == "nt" else "target/debug/ntesim")
        native.parent.mkdir(parents=True, exist_ok=True)
        native.write_bytes(b"binary-v1")
        checked = checkpoint.check("native-build", ["python", "tools/cargo.py", "build",
                                                    "-p", "ntesim-cli", "--locked", "--offline"])
        calls = []
        def execute(command, **kwargs):
            calls.append(command)
            return 0

        with patch.object(checkpoint, "check_plan", return_value=[checked]):
            # First run executes build
            self.assertEqual(checkpoint.run_checkpoint(self.root, execute=execute), 0)
            self.assertEqual(len(calls), 1)

            # Second run with unchanged binary and sources reuses cache
            self.assertEqual(checkpoint.run_checkpoint(self.root, execute=execute), 0)
            self.assertEqual(len(calls), 1)

            # Deleting the artifact invalidates cache and triggers rebuild
            native.unlink()
            self.assertEqual(checkpoint.run_checkpoint(self.root, execute=execute), 0)
            self.assertEqual(len(calls), 2)


class CheckSelectionTests(unittest.TestCase):
    def names(self, *paths):
        return {item["name"] for item in checkpoint.check_plan(ROOT, list(paths))}

    def test_boundary_matrix_separates_native_api_smoke_and_full_browser(self):
        cases = [
            (("docs/NTE_DSL.md",), {"local-links-and-formats", "web-tests"}, {"rust-tests"}),
            (("docs/DEVELOPMENT.md",), {"local-links-and-formats"}, {"rust-tests", "web-tests"}),
            (("tools/checkpoint.py",), {"python-tests"}, {"rust-quality", "web-tests"}),
            ((".github/workflows/deploy-pages.yml",), {"python-tests"}, {"rust-tests", "web-tests"}),
            (("tools/pages_deploy.py",), {"python-tests"}, {"rust-tests", "web-tests"}),
            (("tools/studio_build.py",), {"python-tests", "web-tests", "wasm-build"}, {"rust-tests"}),
            (("configs/verifier-paths.txt",), {"python-tests"}, {"rust-tests", "wasm-build", "web-tests"}),
            (("crates/research/tests/fixtures/profile-variants.csv",), {"rust-tests"}, {"rust-format", "rust-quality", "wasm-build", "web-tests"}),
            (("presets/research/variants.csv",), {"rust-tests", "native-build", "wasm-build", "wasm-smoke"}, {"web-tests", "native-wasm-parity"}),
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

    def test_browser_checks_follow_their_build_and_batch_inputs(self):
        plan = checkpoint.check_plan(ROOT, ['web/src/App.tsx'])
        names = [item['name'] for item in plan]
        self.assertLess(names.index('wasm-build'), names.index('web-types'))
        self.assertLess(names.index('web-types'), names.index('parity-inputs'))
        self.assertLess(names.index('native-build'), names.index('parity-inputs'))
        self.assertLess(names.index('parity-inputs'), names.index('native-wasm-parity'))
        self.assertIn('cache/reviews/q10-research-batch/pilot-request.json',
                      checkpoint.artifact_inputs(ROOT, checkpoint.check('native-wasm-parity', ['python'])))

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
        native = checkpoint.check("oracle:tools/verify_game_runner_cli.py", ["python"])
        self.assertNotIn("target/wasm-bindgen/ntesim_wasm_bg.wasm", checkpoint.artifact_inputs(ROOT, native))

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
                 "docs/NTE_DSL.md", "data/package.json", "crates/research/tests/fixtures/profile-variants.csv", "presets/research/variants.csv", "README.md", "tools/checkpoint.py", "tools/browser_distribution.py", "tools/studio_teams.mts",
                 "tools/native_distribution.py", "tools/studio_build.py", "tools/pages_deploy.py",
                 ".github/workflows/deploy-pages.yml", "LICENSE", "licenses/pcg32-NOTICE.txt")}
        runtime = checkpoint.check_inputs(checkpoint.check("rust-tests", ["python"]), files)
        self.assertIn("crates/core/src/lib.rs", runtime)
        self.assertIn("data/package.json", runtime)
        self.assertIn("crates/research/tests/fixtures/profile-variants.csv", runtime)
        self.assertIn("presets/research/variants.csv", runtime)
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

    def test_oracle_edits_do_not_invalidate_rust_checks_but_do_invalidate_oracles(self):
        files = {path: {} for path in ("crates/core/src/lib.rs", "tools/verify_zero_kit.py", "tools/cargo.py",
                                      "tools/rust_quality_reports.py", "tools/quality/rust-quality-baseline.json")}
        for name in ("rust-tests", "rust-quality"):
            inputs = checkpoint.check_inputs(checkpoint.check(name, ["python"]), files)
            self.assertNotIn("tools/verify_zero_kit.py", inputs)
            self.assertIn("tools/cargo.py", inputs)
        inputs = checkpoint.check_inputs(checkpoint.check("oracle:tools/verify_zero_kit.py", ["python"]), files)
        self.assertIn("tools/verify_zero_kit.py", inputs)
        browser = checkpoint.check_inputs(checkpoint.check("web-tests", ["node"]), files)
        self.assertNotIn("tools/verify_zero_kit.py", browser)
        self.assertIn("crates/core/src/lib.rs", browser)


if __name__ == "__main__":
    unittest.main()
