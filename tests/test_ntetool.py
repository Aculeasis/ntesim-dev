"""Tests for ntetool unified CLI and verification dispatcher."""
from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
from pathlib import Path
import subprocess
import sys
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
import ntetool
from verification_workspace import temporary_directory


def invoke(*args):
    with redirect_stdout(StringIO()) as stdout, redirect_stderr(StringIO()) as stderr:
        status = ntetool.main(list(args))
    return status, stdout.getvalue(), stderr.getvalue()


class NtetoolTests(unittest.TestCase):
    def test_empty_verifier_selection(self):
        with (
            temporary_directory(prefix="ntetool-empty-") as root,
            patch.object(ntetool, "ROOT", Path(root)),
            patch.object(subprocess, "run") as child,
        ):
            status, stdout, stderr = invoke("verify", "--list")
            self.assertEqual((status, stderr), (0, ""))
            self.assertIn("Discovered 0", stdout)
            for cmd in (("verify",), ("verify", "--all"), ("verify", "missing")):
                with self.subTest(cmd=cmd):
                    status, stdout, stderr = invoke(*cmd)
                    self.assertEqual((status, stdout), (1, ""))
                    self.assertIn("No checks ran", stderr)
                    self.assertIn("--list", stderr)
            child.assert_not_called()

    def test_no_matching_verifiers(self):
        with (
            patch.object(ntetool, "discover_verifiers", return_value=[Path("verify_runtime.py")]),
            patch.object(subprocess, "run") as child,
        ):
            for args in (("--filter", "missing"), ("missing",), ("kit",), ("weapon",)):
                with self.subTest(args=args):
                    status, stdout, stderr = invoke("verify", *args, "--list")
                    self.assertEqual(status, 0)
                    self.assertIn("Discovered 0", stdout)
                    self.assertEqual(stderr, "")
                    status, stdout, stderr = invoke("verify", *args)
                    self.assertEqual(status, 1)
                    self.assertEqual(stdout, "")
                    self.assertIn("No checks ran", stderr)
                    self.assertIn("--list", stderr)
            child.assert_not_called()

    def test_nonempty_suite_propagates_runner_result(self):
        parity = Path("verify_wasm_parity.py")
        with patch.object(ntetool, "discover_verifiers", return_value=[parity]):
            for cmd, path, passed, expected in (
                (("verify", "--all"), parity, True, 0),
                (("verify", "wasm_parity"), parity, False, 1),
                (("verify", "parity"), parity, True, 0),
                (("verify", "--filter", "WASM"), parity, False, 1),
            ):
                with self.subTest(cmd=cmd), patch.object(ntetool, "run_single") as runner:
                    runner.return_value = (path, passed, 0.01, "")
                    status, stdout, stderr = invoke(*cmd)
                    runner.assert_called_once_with(path)
                    self.assertEqual(status, expected)
                    self.assertIn("[PASS]" if passed else "[FAIL]", stdout)
                    self.assertEqual(stderr, "")

    def test_retired_aliases_options_and_invalid_filters_do_not_launch_children(self):
        with patch.object(subprocess, "run") as child:
            for cmd in (
                ("verify-kit",), ("verify-weapon",),
                ("verify", "--category", "kits"), ("verify", "--jobs", "2"),
                ("verify", "--filter", "["),
            ):
                with self.subTest(cmd=cmd), redirect_stderr(StringIO()):
                    with self.assertRaises(SystemExit) as result:
                        ntetool.main(list(cmd))
                    self.assertEqual(result.exception.code, 2)
            child.assert_not_called()

    def test_serial_suite_keeps_failure_and_fail_fast(self):
        paths = [Path("verify_first.py"), Path("verify_second.py")]
        for fail_fast, count in ((False, 2), (True, 1)):
            with (
                self.subTest(fail_fast=fail_fast),
                patch.object(ntetool, "run_single", side_effect=[
                    (paths[0], False, 0.01, "failure detail"),
                    (paths[1], True, 0.01, ""),
                ]) as run,
                redirect_stdout(StringIO()) as stdout,
            ):
                self.assertEqual(ntetool.run_suite(paths, fail_fast=fail_fast), 1)
                self.assertEqual(run.call_count, count)
                self.assertEqual([call.args[0] for call in run.call_args_list], paths[:count])
                self.assertIn("failure detail", stdout.getvalue())

    def test_check_file_syntax_valid_and_invalid(self):
        with temporary_directory(prefix='ntetool-syntax-') as tmpdir:
            tmp = Path(tmpdir)
            good_json = tmp / "good.json"
            good_json.write_text('{"valid": [1, 2, 3]}', encoding="utf-8")
            good_toml = tmp / "good.toml"
            good_toml.write_text('val = 42\n', encoding="utf-8")
            bad_json = tmp / "bad.json"
            bad_json.write_text('{"broken": ', encoding="utf-8")

            errors = ntetool.check_file_syntax(tmp, [good_json, good_toml])
            self.assertEqual(errors, [])

            errors = ntetool.check_file_syntax(tmp, [bad_json])
            self.assertEqual(len(errors), 1)
            self.assertIn("syntax error", errors[0])

    def test_check_markdown_links_valid_and_broken(self):
        with temporary_directory(prefix='ntetool-markdown-') as tmpdir:
            tmp = Path(tmpdir)
            doc_a = tmp / "doc_a.md"
            doc_b = tmp / "doc_b.md"
            doc_a.write_text("# Doc A\n\nLink to [Doc B](doc_b.md#section-b)\n", encoding="utf-8")
            doc_b.write_text("# Doc B\n\n## Section B\nContent here.\n", encoding="utf-8")

            errors = ntetool.check_markdown_links(tmp, [doc_a, doc_b])
            self.assertEqual(errors, [])

            # Broken anchor
            doc_broken = tmp / "broken.md"
            doc_broken.write_text("[Missing Section](doc_b.md#nonexistent)\n", encoding="utf-8")
            errors = ntetool.check_markdown_links(tmp, [doc_broken])
            self.assertEqual(len(errors), 1)
            self.assertIn("missing local anchor", errors[0])

            # Missing target file
            doc_missing = tmp / "missing_target.md"
            doc_missing.write_text("[Nowhere](does_not_exist.md)\n", encoding="utf-8")
            errors = ntetool.check_markdown_links(tmp, [doc_missing])
            self.assertEqual(len(errors), 1)
            self.assertIn("missing local link target", errors[0])

    def test_cli_execution_help_and_lists(self):
        for cmd in (
            ["--help"],
            ["verify", "--list"],
        ):
            with self.subTest(cmd=cmd):
                result = subprocess.run(
                    [sys.executable, str(ROOT / "tools/ntetool.py"), *cmd],
                    cwd=ROOT,
                    capture_output=True,
                    text=True,
                    encoding="utf-8",
                )
                self.assertEqual(result.returncode, 0)


if __name__ == "__main__":
    unittest.main()
