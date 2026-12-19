from contextlib import redirect_stdout
import io
import json
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
from verify_wasm_parity import compare_exact_report
import verification_workspace as workspace


class VerificationReceiptTests(unittest.TestCase):
    def test_default_keeps_existing_bytes_and_does_not_create_missing_receipt(self):
        with workspace.temporary_directory(prefix="receipt-") as directory, \
             patch.object(workspace, "ROOT", Path(directory)), redirect_stdout(io.StringIO()):
            path = Path(directory) / "reviews/oracle.json"
            self.assertFalse(workspace.write_review_receipt(path, {"new": True}))
            self.assertFalse(path.parent.exists())
            path.parent.mkdir()
            path.write_bytes(b'{"historical":true}\r\n')
            self.assertFalse(workspace.write_review_receipt(path, {"new": True}))
            self.assertEqual(path.read_bytes(), b'{"historical":true}\r\n')
            self.assertTrue(workspace.write_review_receipt(path, {"new": True}, refresh=True))
            cached = Path(directory) / 'cache/reviews/oracle.json'
            self.assertEqual(json.loads(cached.read_text()), {"new": True})
            self.assertEqual(path.read_bytes(), b'{"historical":true}\r\n')
            self.assertTrue(workspace.write_review_receipt(cached, {"new": 2}, refresh=True))
            self.assertEqual(json.loads(cached.read_text()), {"new": 2})
            with self.assertRaises(ValueError):
                workspace.write_review_receipt(Path(directory) / "outside.json", {}, refresh=True)

    def test_receipt_paths_reject_traversal_siblings_and_redirected_ancestors(self):
        with workspace.temporary_directory(prefix='receipt-paths-') as directory, \
             patch.object(workspace, 'ROOT', Path(directory)):
            root = Path(directory)
            for path in ('reviews/../escape.json', 'cache/reviews/../escape.json', '.cache/reviews/../escape.json',
                         'reviews-sibling/out.json', 'cache/reviews-sibling/out.json', '.cache/reviews-sibling/out.json',
                         'reviews', root.parent / 'reviews/out.json'):
                with self.subTest(path=path), self.assertRaises(ValueError):
                    workspace.write_review_receipt(path, {}, refresh=True)
            original = Path.is_symlink
            for redirected in (root / 'cache', root / 'cache/reviews', root / 'reviews'):
                with self.subTest(redirected=redirected), \
                     patch.object(Path, 'is_symlink', lambda p: p == redirected or original(p)), \
                     self.assertRaises(ValueError):
                    workspace.review_receipt_path(root / 'reviews/out.json')
            with patch.object(Path, 'is_junction', lambda p: p == root / 'cache', create=True), \
                 self.assertRaises(ValueError):
                workspace.review_receipt_path('reviews/out.json')

    def test_parity_rejects_different_reports_with_matching_counts_and_digests(self):
        for kind, report, change in (
            ("source:control", {"hits": ["A"], "total_damage_exact": "1/1"}, {"hits": ["B"]}),
            ("source:control", {"events_processed": 1, "execution_completed": True},
              {"execution_completed": False}),
            ("source:control", {"completed": True}, {"completed": 1}),
            ("game_suite", {"damage": 2**100}, {"damage": 2**100 + 1}),
        ):
            with self.subTest(kind=kind):
                native = {"reports": [report]} if kind == "game_suite" else report
                wasm = [report] if kind == "game_suite" else {"data": report}
                pair = dict(id=kind, native=json.dumps(native), wasm=json.dumps(wasm))
                compare_exact_report(pair)
                changed = {**report, **change}
                changed = [changed] if kind == "game_suite" else {"data": changed}
                with self.assertRaisesRegex(AssertionError, kind):
                    compare_exact_report(dict(pair, wasm=json.dumps(changed)))


if __name__ == "__main__":
    unittest.main()
