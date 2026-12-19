"""Run maintained verifiers and shared syntax/link checks."""
from __future__ import annotations

import argparse
from pathlib import Path
import re
import subprocess
import sys
import time

from cpu_limit import limit_cpus
from file_checks import check_syntax, markdown_errors, repository_markdown_files

ROOT = Path(__file__).resolve().parents[1]


def discover_verifiers() -> list[Path]:
    return sorted((ROOT / "tools").glob("verify_*.py"))


def run_single(verifier: Path) -> tuple[Path, bool, float, str]:
    start = time.perf_counter()
    result = subprocess.run(
        [sys.executable, str(verifier)], cwd=ROOT, capture_output=True,
        text=True, encoding="utf-8", errors="replace",
    )
    output = result.stdout + ("\n" + result.stderr if result.stderr else "")
    return verifier, result.returncode == 0, time.perf_counter() - start, output


def run_suite(verifiers: list[Path], *, fail_fast=False, verbose=False) -> int:
    if not verifiers:
        print("No checks ran. No verifiers matched; use verify --list.", file=sys.stderr)
        return 1
    failed = False
    for verifier in verifiers:
        path, passed, duration, output = run_single(verifier)
        print(f"[{'PASS' if passed else 'FAIL'}] {path.name} ({duration:.2f}s)")
        if output.strip() and (verbose or not passed or len(verifiers) == 1):
            print(output.strip())
        failed |= not passed
        if not passed and fail_fast:
            break
    return int(failed)


def check_markdown_links(root: Path, paths: list[str | Path] | None = None) -> list[str]:
    return list(markdown_errors(root, paths, read_error="target"))


def check_file_syntax(root: Path, paths: list[str | Path]) -> list[str]:
    errors = []
    for p in paths:
        path = Path(p) if Path(p).is_absolute() else root / p
        if not path.is_file():
            continue
        rel = path.relative_to(root).as_posix() if path.is_relative_to(root) else str(path)
        try:
            check_syntax(path)
        except Exception as error:
            errors.append(f"{rel}: syntax error: {error}")
    return errors


def main(argv: list[str] | None = None) -> int:
    limit_cpus()
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command")
    verify = sub.add_parser("verify", help="Run maintained verification oracles serially")
    verify.add_argument("target", nargs="?", help="Verifier name or name fragment")
    verify.add_argument("--all", action="store_true", help="Select all maintained verifiers")
    verify.add_argument("--filter", "-f", help="Filter verifier filenames by regex")
    verify.add_argument("--list", "-l", action="store_true", help="List without executing")
    verify.add_argument("--fail-fast", action="store_true")
    verify.add_argument("--verbose", "-v", action="store_true")
    links = sub.add_parser("check-links", help="Validate local Markdown links and anchors")
    links.add_argument("paths", nargs="*", help="Optional Markdown files or directories")
    syntax = sub.add_parser("check-syntax", help="Check JSON and TOML syntax")
    syntax.add_argument("paths", nargs="+")
    args = parser.parse_args(argv)

    if args.command == "verify":
        verifiers = discover_verifiers()
        if args.target and args.target != "all":
            target = args.target.lower().strip()
            exact = [path for path in verifiers if path.stem == f"verify_{target}"]
            verifiers = exact or [path for path in verifiers if target in path.name.lower()]
        if args.filter:
            try:
                pattern = re.compile(args.filter, re.IGNORECASE)
            except re.error as error:
                parser.error(f"invalid verifier filter: {error}")
            verifiers = [path for path in verifiers if pattern.search(path.name)]
        if args.list:
            print(f"Discovered {len(verifiers)} matching verifier(s):")
            for path in verifiers:
                print(f"  {path.name}")
            return 0
        return run_suite(verifiers, fail_fast=args.fail_fast, verbose=args.verbose)
    if args.command == "check-links":
        errors = check_markdown_links(ROOT, args.paths or None)
        count = len(args.paths) if args.paths else len(repository_markdown_files(ROOT))
        label = f"Markdown links: {count} document(s)"
    elif args.command == "check-syntax":
        errors = check_file_syntax(ROOT, args.paths)
        label = f"Syntax: {len(args.paths)} structured file(s)"
    else:
        parser.print_help()
        return 0
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print(f"{label} verified.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
