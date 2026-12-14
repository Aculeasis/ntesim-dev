import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time
from urllib.parse import urlsplit
from uuid import uuid4

from cargo_workspace import is_runtime_source, package_graph
from cpu_limit import limit_cpus
from file_checks import check_syntax, link_errors, markdown_errors, repository_markdown_files
from source_matches import language, merged, new_matches
from tool_output import run_logged

ROOT = Path(__file__).resolve().parents[1]
VERSION = 5
DEV_CLEAN_INTERVAL = 7 * 24 * 60 * 60
BUILD_PACKAGES = {"native-build": "ntesim-cli", "wasm-build": "ntesim-wasm"}
PROXY_ALIASES = {
    "HTTP_PROXY", "HTTPS_PROXY", "FTP_PROXY", "ALL_PROXY", "WS_PROXY", "WSS_PROXY",
    "BUNDLE_HTTP_PROXY", "BUNDLE_HTTPS_PROXY", "DOCKER_HTTP_PROXY", "DOCKER_HTTPS_PROXY",
    "NPM_CONFIG_HTTP_PROXY", "NPM_CONFIG_HTTPS_PROXY", "NPM_CONFIG_PROXY", "PIP_PROXY",
    "YARN_HTTPS_PROXY", "YARN_HTTP_PROXY",
}

DEFAULT_CRATE_UPSTREAM = {
    "ntesim-contracts": {"ntesim-contracts"},
    "ntesim-core": {"ntesim-contracts", "ntesim-core"},
    "ntesim-data": {"ntesim-contracts", "ntesim-data"},
    "ntesim-content": {"ntesim-contracts", "ntesim-core", "ntesim-data", "ntesim-content"},
    "ntesim-research": {"ntesim-contracts", "ntesim-core", "ntesim-data", "ntesim-content", "ntesim-research"},
    "ntesim-cli": {"ntesim-contracts", "ntesim-core", "ntesim-data", "ntesim-content", "ntesim-research", "ntesim-cli"},
    "ntesim-wasm": {"ntesim-contracts", "ntesim-core", "ntesim-data", "ntesim-content", "ntesim-research", "ntesim-wasm"},
}
DEFAULT_PACKAGE_OWNERS = {
    "ntesim-contracts": "contracts",
    "ntesim-core": "core",
    "ntesim-data": "data",
    "ntesim-content": "content",
    "ntesim-research": "research",
    "ntesim-cli": "cli",
    "ntesim-wasm": "wasm",
}


def crate_upstream_closure(edges, package_name):
    if package_name not in edges:
        return DEFAULT_CRATE_UPSTREAM.get(package_name, {package_name})
    closure = {package_name}
    while True:
        expanded = closure | {dep for pkg in closure for dep in edges[pkg] if dep in edges}
        if expanded == closure:
            break
        closure = expanded
    return closure


def cargo_configuration(name):
    return (name in {"Cargo.toml", "Cargo.lock", "rust-toolchain.toml", ".cargo/config.toml"}
            or name.startswith("crates/") and name.endswith("/Cargo.toml"))


def package_test_inputs(root, package_name, files):
    packages, edges = package_graph(root)
    closure = crate_upstream_closure(edges, package_name)
    pkg_dirs = DEFAULT_PACKAGE_OWNERS | {pkg: owner for owner, pkg in packages.items()}
    prefixes = [f"crates/{pkg_dirs[pkg]}/" for pkg in closure if pkg in pkg_dirs]
    exact = {"tools/cargo.py", "tools/cargo_workspace.py", "tools/checkpoint.py", "tools/cpu_limit.py",
             "tools/tool_output.py"}
    # Cargo unifies dependency features across selected workspace members.
    exact.update(filter(cargo_configuration, files))
    if "ntesim-data" in closure:
        prefixes.extend(("data/", "presets/research/"))
        exact.update(("examples/build-stats.json", "reviews/s1-mint-a0/build.json"))
    if "ntesim-content" in closure:
        prefixes.extend(("examples/", "presets/"))
    if "ntesim-research" in closure:
        prefixes.extend(("fixtures/", "research/", "reviews/"))
    pfx = tuple(prefixes)
    return {path: value for path, value in files.items() if path in exact or path.startswith(pfx)}


def executable_identity(command):
    binary = shutil.which(command)
    if not binary:
        return None
    stat = Path(binary).stat()
    return [str(Path(binary).resolve()), stat.st_size, stat.st_mtime_ns]


def package_check_key(root, package_name, files):
    inputs = package_test_inputs(root, package_name, files)
    identity = executable_identity(sys.executable)
    environment = check_environment_fingerprint(root)
    value = {"version": VERSION, "root": str(root.resolve()), "package": package_name,
             "files": inputs, "environment": environment, "python": sys.version, "binary": identity}
    return hashlib.sha256(json.dumps(value, sort_keys=True).encode("utf-8")).hexdigest()


def git(root, *args, input=None, allow_missing=False):
    # Windows can drop empty Git config values from the native environment when Python restores them.
    result = subprocess.run(["git", "-C", str(root), *args], input=input, capture_output=True,
                            env=os.environ.copy())
    if result.returncode and not (allow_missing and result.returncode == 1):
        raise ValueError(result.stderr.decode("utf-8", errors="replace").strip())
    return result.stdout


def head_id(root):
    return git(root, "rev-parse", "--verify", "--quiet", "HEAD", allow_missing=True).decode().strip()


def index_files(root):
    files = {}
    for entry in git(root, "ls-files", "--stage", "-z").split(b"\0"):
        if not entry:
            continue
        metadata, name = entry.split(b"\t", 1)
        mode, oid, stage = metadata.decode().split()
        if stage != "0" or mode not in ("100644", "100755"):
            raise ValueError("checkpoint requires resolved regular files; unsupported index entry: "
                             + name.decode("utf-8"))
        files[name.decode("utf-8")] = {"mode": mode, "oid": oid}
    return files


def head_files(root, head):
    files = {}
    if head:
        for entry in git(root, "ls-tree", "-r", "-z", head).split(b"\0"):
            if entry:
                metadata, name = entry.split(b"\t", 1)
                mode, kind, oid = metadata.decode().split()
                if kind != "blob":
                    raise ValueError("checkpoint does not support submodules")
                files[name.decode("utf-8")] = {"mode": mode, "oid": oid}
    return files


def worktree_files(root):
    resolved_root = root.resolve()
    indexed = index_files(root)
    names = set(indexed)
    names.update(name.decode("utf-8") for name in
                 git(root, "ls-files", "--others", "--exclude-standard", "-z").split(b"\0") if name)
    files = {}
    for name in sorted(names):
        path = root / name
        if path.is_symlink() or getattr(path, "is_junction", lambda: False)():
            raise ValueError(f"checkpoint does not follow symlinks/junctions: {name}")
        if not path.resolve().is_relative_to(resolved_root):
            raise ValueError(f"checkpoint path escapes the checkout: {name}")
        if not path.exists():
            continue
        if not path.is_file():
            raise ValueError(f"checkpoint input is not a regular file: {name}")
        mode = indexed.get(name, {}).get("mode", "100644")
        if os.name != "nt":
            mode = "100755" if path.stat().st_mode & 0o111 else "100644"
        files[name] = {"mode": mode, "sha256": hashlib.sha256(path.read_bytes()).hexdigest()}
    quoted = [json.dumps(name, ensure_ascii=False) for name in files]
    if quoted:
        # Git applies the same attributes/line-ending filters as staging, without writing objects.
        oids = git(root, "hash-object", "--stdin-paths",
                   input=("\n".join(quoted) + "\n").encode("utf-8")).decode().splitlines()
        if len(oids) != len(files):
            raise ValueError("incomplete Git input fingerprint")
        for value, oid in zip(files.values(), oids):
            value["oid"] = oid
    return files


def tree_files(files):
    return {name: {"mode": value["mode"], "oid": value["oid"]} for name, value in files.items()}


def changed_files(before, after):
    return sorted(name for name in before.keys() | after.keys() if before.get(name) != after.get(name))


def check(name, command, env=None):
    return {"name": name, "command": command, "env": env or {}}


def browser_boundaries(changed, *, full=False, wasm_smoke=False):
    web = any(name.startswith(("web/", "crates/wasm/js/")) or name.startswith("tools/")
              and name.endswith((".mjs", ".js", ".mts"))
              or name.startswith("docs/") and name.endswith(".NTE_DSL.md")
              or name in ("docs/NTE_DSL.md", "tools/browser_distribution.py", "tools/native_distribution.py", "tools/studio_build.py", "LICENSE")
              or name.startswith("licenses/") for name in changed)
    browser = full or web
    api = any(name.startswith(("crates/wasm/", "crates/content/src/dsl/",
                              "crates/content/src/simulation/model/", "crates/content/src/simulation/report/"))
              for name in changed)
    toolchain = any(name == "Cargo.toml" or name.startswith(("crates/", ".cargo/")) and name.endswith(("/Cargo.toml", "config.toml"))
                    or name in ("Cargo.lock", "rust-toolchain.toml") for name in changed)
    bundled = any(name.startswith("presets/research/") and name.endswith((".csv", ".json")) for name in changed)
    return browser, browser or wasm_smoke or api or toolchain or bundled


def game_script_checks(root, changed, *, full):
    compiler_changed = any(name.startswith("crates/content/src/dsl/") and name.endswith(".rs")
                           and "/tests/" not in name and not name.endswith(("/tests.rs", "_tests.rs"))
                           for name in changed)
    if full or compiler_changed:
        listed = git(root, "ls-files", "-z", "--cached", "--others", "--exclude-standard",
                     "--", "examples/*.nte", "presets/*.nte")
        candidates = [path.decode("utf-8") for path in listed.split(b"\0") if path]
    else:
        candidates = changed
    cli = root / "target/debug" / ("ntesim.exe" if os.name == "nt" else "ntesim")
    return [check(f"validate-script:{path}", [str(cli), "validate-script", path])
            for path in sorted(candidates)
            if path.startswith(("examples/", "presets/")) and path.endswith(".nte")
            and not re.fullmatch(r"examples/synthetic-[^/]*\.nte", path) and (root / path).is_file()]


def is_scenario_fixture(name):
    return name.startswith(("examples/", "presets/studio/", "presets/native/")) and name.endswith((".nte", ".json"))


def affected_packages(root, changed, bundled, all_packages, wasm):
    owners = {name.split("/")[1] for name in changed if name.startswith("crates/") and len(name.split("/")) > 2}
    if bundled or "examples/build-stats.json" in changed:
        owners.add("data")
    if any(is_scenario_fixture(name) for name in changed):
        owners.add("content")
    if all_packages or any(name in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml", ".cargo/config.toml")
                           for name in changed):
        owners = {path.name for path in (root / "crates").iterdir() if (path / "Cargo.toml").is_file()}
    packages, edges = package_graph(root)
    affected = {packages[owner] for owner in owners if owner in packages}
    while True:
        expanded = affected | {pkg for pkg, deps in edges.items() if affected.intersection(deps)}
        if expanded == affected:
            break
        affected = expanded
    if not wasm:
        affected.discard("ntesim-wasm")
    if not affected:
        raise ValueError("cannot select affected Rust crates")
    return affected


def check_plan(root, changed, *, full=False, wasm_smoke=False):
    # Deletions still need a static pass: removing Markdown can leave inbound links broken.
    docs = [name for name in changed if name.lower().endswith(".md")]
    structured = [name for name in changed if name.endswith((".json", ".toml")) and (root / name).is_file()]
    model_inputs = full or any(name.startswith(("fixtures/", "research/", "reviews/")) for name in changed)
    rust_source = full or any(name.endswith(".rs") or name.startswith(".cargo/") or name in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml")
               or name.startswith("crates/") and name.endswith("Cargo.toml") for name in changed)
    bundled = any(name.startswith("presets/research/") and name.endswith((".csv", ".json")) for name in changed)
    fixtures = any(is_scenario_fixture(name) or name.startswith("crates/") and "/tests/fixtures/" in name
                   for name in changed)
    rust = rust_source or bundled or fixtures
    runtime = full or any(name.startswith("crates/") and "/tests/" not in name and not name.endswith("/tests.rs")
                  and name.endswith((".rs", "Cargo.toml"))
                  or name.startswith(".cargo/")
                  or name in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml") for name in changed) or model_inputs or bundled
    data = full or any(name.startswith("data/") for name in changed)
    scenarios = any(name.startswith(("examples/", "presets/")) and not name.endswith(".md") for name in changed)
    # Check browser integration when its API or delivery boundary is affected.
    browser, wasm = browser_boundaries(changed, full=full, wasm_smoke=wasm_smoke)
    parity = browser or any(name in ("tools/verify_wasm_parity.py", "tools/verification_engine.py") for name in changed)
    wasm = wasm or parity or "tools/wasm_bindings.py" in changed
    tooling = any(name.startswith(("tools/", "tests/", ".codex/", ".githooks/"))
                  or name == ".github/workflows/deploy-pages.yml"
                  or name in (".gitattributes", ".gitignore") for name in changed)
    unknown = [name for name in changed if not name.endswith(".md")
               and not name.startswith(("crates/", "data/", "docs/", "openspec/", ".agents/", "examples/", "presets/", "web/", "tools/",
                                        ".cargo/", "tests/", ".codex/", ".githooks/", "reviews/", "research/", "fixtures/", "licenses/"))
               and name not in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "clippy.toml", ".gitattributes", ".gitignore",
                                "LICENSE", "NOTICE", ".github/workflows/deploy-pages.yml")]
    if unknown:
        raise ValueError("classify new checkpoint inputs before committing: " + ", ".join(unknown[:10]))
    commands = [check("repository-privacy", ["python", "tools/checkpoint.py", "privacy"])]
    if docs:
        commands.append(check("local-links-and-formats", ["python", "tools/checkpoint.py", "static", *docs]))
    if structured:
        commands.append(check("structured-syntax", ["python", "tools/checkpoint.py", "syntax", *structured]))
    if rust_source:
        commands.append(check("rust-format", ["python", "tools/cargo.py", "fmt", "--all", "--", "--check"]))
    if browser:
        commands.append(check("web-format", ["node", "tools/web.mjs", "format-check"]))
    if (root / "openspec/config.yaml").is_file() and (full or any(
            name.startswith(("openspec/", ".agents/")) or name == "tools/openspec.py" for name in changed)):
        commands.append(check("openspec-validation", ["python", "tools/openspec.py", "validate",
                              "--all", "--strict", "--no-interactive", "--concurrency", "4"]))
        commands.append(check("openspec-archive-tasks", ["python", "tools/openspec.py", "validate",
                              "--archived", "--strict", "--no-interactive", "--concurrency", "4"]))
    if tooling or data:
        commands.append(check("python-tests", ["python", "tools/python_tests.py"]))
    elif rust_source:
        commands.append(check("rust-architecture", ["python", "tools/python_tests.py",
                                                    "--pattern", "test_architecture.py"]))
    if rust or model_inputs:
        affected = affected_packages(root, changed, bundled, full or model_inputs, wasm or fixtures)
        args = ["python", "tools/cargo.py", "test", "--locked", "--offline"]
        for package in sorted(affected):
            args += ["-p", package]
        commands.append(check("rust-tests", args))
    if rust_source or "clippy.toml" in changed:
        commands.append(check("rust-quality", ["python", "tools/cargo.py", "clippy", "--workspace",
                                               "--all-targets", "--locked", "--offline", "--", "-D", "warnings"]))
    if runtime or data or scenarios or wasm:
        commands.append(check("native-build", ["python", "tools/cargo.py", "build", "-p", "ntesim-cli", "--locked", "--offline"]))
        commands.extend(game_script_checks(root, changed, full=full))
    if wasm:
        commands.append(check("wasm-build", ["python", "tools/cargo.py", "build", "-p", "ntesim-wasm", "--release",
                                            "--target", "wasm32-unknown-unknown", "--locked", "--offline"]))
    if browser:
        commands.append(check("web-types", ["node", "tools/web.mjs", "check"]))
    if parity:
        commands.append(check("parity-inputs", ["python", "tools/verification_engine.py", "--prepare-batch-inputs"]))
        commands.append(check("native-wasm-parity", ["python", "tools/verify_wasm_parity.py", "--output",
                                                    "cache/verification/checkpoint-wasm-parity.json"]))
    if browser:
        commands.append(check("web-tests", ["node", "tools/web.mjs", "test"],
                              {"NTESIM_VERIFY_NATIVE": "1", "NTESIM_VERIFY_WEAPON": "",
                               "NTESIM_TEST_LOOPBACK": ""}))
    elif wasm:
        commands.append(check("wasm-smoke", ["node", "tools/web.mjs", "test",
                                             "tests/wasm_contract.test.mjs", "tests/wasm_loading.test.mjs"]))
    return commands


def full_check_plan(root, changed):
    return check_plan(root, changed, full=True)


def covers_check(completed, required):
    if completed == {**required, "exit_code": 0}:
        return True
    if required["name"] == "rust-architecture":
        return completed == {**check("python-tests", ["python", "tools/python_tests.py"]),
                             "exit_code": 0}
    if required["name"] == "wasm-smoke" and completed.get("name") == "web-tests":
        return (completed.get("exit_code") == 0
                and completed.get("command") == ["node", "tools/web.mjs", "test"]
                and completed.get("env") == {"NTESIM_VERIFY_NATIVE": "1", "NTESIM_VERIFY_WEAPON": "",
                                             "NTESIM_TEST_LOOPBACK": ""})
    if completed.get("name") != "rust-tests" or required["name"] != "rust-tests" or completed.get("exit_code") != 0:
        return False
    if completed.get("env") != required["env"]:
        return False
    command = completed.get("command", [])
    expected = required["command"]
    if command[:5] != expected[:5] or len(command[5:]) % 2 or any(arg != "-p" for arg in command[5::2]):
        return False
    return set(expected[6::2]).issubset(command[6::2])


def check_inputs(item, files, root=ROOT):
    name = item["name"]
    if name in ("repository-privacy", "local-links-and-formats", "structured-syntax", "markdown-links"):
        return None
    if name in BUILD_PACKAGES:
        inputs = package_test_inputs(root, BUILD_PACKAGES[name], files)
        # Both binaries embed cargo.py's workspace-wide engine source hash.
        for path, value in files.items():
            if path.startswith("crates/") and (path.endswith("/Cargo.toml") or is_runtime_source(Path(path))):
                inputs[path] = value
        if name == "wasm-build" and "tools/wasm_bindings.py" in files:
            inputs["tools/wasm_bindings.py"] = files["tools/wasm_bindings.py"]
        return inputs
    if name == "rust-format":
        prefixes = ("crates/",)
        exact = {"Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "rustfmt.toml", ".rustfmt.toml"}
    elif name in ("web-types", "web-format"):
        prefixes = ("web/", "crates/wasm/js/", "examples/", "presets/")
        exact = {path for path in files if path.startswith("tools/") and path.endswith((".mjs", ".js", ".mts"))}
    elif name in ("rust-tests", "rust-quality"):
        prefixes = ("crates/", "data/", "examples/", "presets/", "fixtures/", "research/", "reviews/")
        exact = {"Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "tools/cargo.py",
                 ".cargo/config.toml", "tools/cargo_workspace.py"}
        if name == "rust-quality":
            exact.add("clippy.toml")
    elif name.startswith("oracle:") or name == "native-wasm-parity":
        prefixes = ("crates/", "data/", "examples/", "presets/", "fixtures/", "research/", "reviews/")
        exact = {"Cargo.toml", "Cargo.lock", "rust-toolchain.toml"}
        exact.update(path for path in files if path.startswith("tools/") and path.endswith(".py"))
    elif name in ("web-tests", "wasm-smoke"):
        prefixes = ("web/", "crates/", "data/", "examples/", "presets/", "fixtures/",
                    "research/", "reviews/", "tests/fixtures/", "licenses/")
        exact = {"Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "tools/cargo.py", "LICENSE",
                 "tools/browser_distribution.py", "tools/native_distribution.py", "tools/wasm_bindings.py", "tools/studio_build.py",
                 "docs/NTE_DSL.md"}
        exact.update(path for path in files if path.startswith("docs/") and path.endswith(".NTE_DSL.md"))
        exact.update(path for path in files if path.startswith("tools/") and path.endswith((".mjs", ".js", ".mts")))
    elif name == "python-tests":
        return files
    else:
        return None
    exact.update(("tools/checkpoint.py", "tools/cpu_limit.py", "tools/tool_output.py"))
    if name in ("web-types", "web-format"):
        exact.add("tools/studio_build.py")
    return {path: value for path, value in files.items() if path in exact or path.startswith(prefixes)}


def artifact_inputs(root, item):
    native = "target/debug/ntesim.exe" if os.name == "nt" else "target/debug/ntesim"
    name = item["name"]
    names = []
    if name in ("web-tests", "wasm-smoke", "native-wasm-parity", "native-build", "wasm-build") or name.startswith("oracle:"):
        if name != "wasm-build":
            names.append(native)
        if name not in ("oracle:tools/verify_game_runner_cli.py", "native-build"):
            names.extend(("target/wasm-bindgen/ntesim_wasm_bg.wasm", "target/wasm-bindgen/bindings.js"))
    if name == "native-wasm-parity":
        names.append("cache/reviews/q10-research-batch/pilot-request.json")
    if name in ("web-format", "web-types", "web-tests", "wasm-smoke"):
        modules = "cache/web/node_modules/"
        launcher = {"web-format": "prettier/bin/prettier.cjs", "web-types": "typescript/bin/tsc"}
        names.extend((modules + ".package-lock.json", modules + launcher.get(name, "tsx/dist/cli.mjs")))
        if name in ("web-tests", "wasm-smoke"):
            names.append(modules + "tsx/dist/loader.mjs")
    artifacts = {}
    for name in names:
        path = root / name
        if path.is_file():
            with path.open("rb") as stream:
                artifacts[name] = hashlib.file_digest(stream, "sha256").hexdigest()
        else:
            artifacts[name] = None
    return artifacts


def check_environment(root):
    # Desktop command sandboxes supply new temp/AppData paths on every invocation.
    # Use the same local paths for execution and fingerprints, not ignored cache inputs.
    temporary = str(root.resolve() / "cache/tmp")
    env = {**os.environ, "TEMP": temporary, "TMP": temporary}
    if os.name == "nt":
        env["LOCALAPPDATA"] = str(root.resolve() / "cache/checkpoint/localappdata")
    return env


def check_environment_fingerprint(root):
    env = check_environment(root)
    # Only the managed gateway's port rotates. Keep the actual URL in child processes.
    gateways = set()
    if env.get("CODEX_NETWORK_PROXY_ACTIVE") == "1":
        gateways = {env.get(key) for key in ("HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY")}
    ephemeral_prefixes = ("ANTIGRAVITY_", "EFC_", "RPC_")
    ephemeral_suffixes = ("PORT", "_PORT")
    filtered = {}
    for key, value in env.items():
        if key == "NTESIM_TOOL_VERBOSE" or key.startswith(ephemeral_prefixes) or key.endswith(ephemeral_suffixes):
            continue
        if key in ("_TEMP", "_TMP", "_LOCALAPPDATA", "FPS_BROWSER_APP_PROFILE_STRING", "FPS_BROWSER_USER_PROFILE_STRING"):
            continue
        if key in ("CODEX_TOOL_CALL_ID", "CODEX_SESSION_ID", "CODEX_THREAD_ID", "SHLVL", "_"):
            continue
        if value in gateways and key.upper() in PROXY_ALIASES:
            value = re.sub(r"^((?:https?|socks5h?)://(?:127\.0\.0\.1|localhost|\[::1\])):\d+(/?)$",
                           r"\1:managed\2", value, flags=re.IGNORECASE)
        filtered[key] = value
    return filtered


def check_key(root, item, files):
    inputs = check_inputs(item, files, root)
    if inputs is None:
        return None
    artifacts = artifact_inputs(root, item)
    if item["name"] in BUILD_PACKAGES and None in artifacts.values():
        return None
    command = item["command"][0]
    identity = [executable_identity(sys.executable if command == "python" else command)]
    if item["name"] == "native-wasm-parity":
        identity.append(executable_identity("node"))
    if item["name"] == "wasm-build":
        suffix = ".exe" if os.name == "nt" else ""
        for tool in ("wasm-bindgen", "wasm-opt"):
            local = root / "cache" / tool / "bin" / (tool + suffix)
            identity.append(executable_identity(str(local) if local.is_file() else tool))
    environment = check_environment_fingerprint(root)
    value = {"version": VERSION, "root": str(root.resolve()), "check": item, "files": inputs,
             "artifacts": artifacts, "environment": environment,
             "python": sys.version, "binary": identity}
    return hashlib.sha256(json.dumps(value, sort_keys=True).encode("utf-8")).hexdigest()


def load_json_object(path):
    try:
        value = json.loads(path.read_text(encoding="utf-8"))
        return value if isinstance(value, dict) else {}
    except (OSError, ValueError):
        return {}


def save_json(path, value):
    temporary = path.with_name(f"{path.stem}-{uuid4().hex}.json")
    temporary.write_text(json.dumps(value, ensure_ascii=False, sort_keys=True) + "\n", encoding="utf-8")
    temporary.replace(path)


def syntax_checks(root, names):
    for name in sorted(names):
        path = root / name
        if path.is_file():
            check_syntax(path)


def check_links(root, paths=None):
    errors = list(markdown_errors(root, paths))
    if errors:
        raise ValueError("\n".join(errors))


def privacy_checks(root):
    """Check commit-eligible inputs, not ignored private files or Git history."""
    names = set(git(root, "ls-files", "--cached", "--others", "--exclude-standard", "-z").decode().split("\0"))
    patterns = {
        "machine path": re.compile(r"(?i)(?<![a-z0-9_])[a-z]:[/\\]+[^\s\"'`<>]*|/(?:Users|home|mnt|Volumes)/[^\s\"'`<>]+|"
                                   + re.escape(root.resolve().as_posix())),
        "credential literal": re.compile(r"(?<![A-Za-z0-9_])(?:gh[pousr]_[A-Za-z0-9]{20,}|AKIA[A-Z0-9]{16}|sk-(?:proj-)?[A-Za-z0-9_-]{24,})(?![A-Za-z0-9_])|-----BEGIN (?:[A-Z]+ )?PRIVATE KEY-----"),
        "credential assignment": re.compile(r"(?i)\b[A-Z_]*(?:API_?KEY|ACCESS_?TOKEN|PASSWORD|CLIENT_?SECRET)[A-Z_]*[\"']?\s*[:=]\s*[\"'][A-Za-z0-9_+/=-]{24,}[\"']"),
        "proxy endpoint": re.compile(r"(?i)(?:https?|socks5?h?)://[^\s\"'`<>]+"),
    }
    errors = []
    for name in sorted(names - {""}):
        path = root / name
        if not path.exists():
            continue
        parts = Path(name).parts
        if any(part in (".local", ".venv", "venv", ".aws", ".qoder") for part in parts) or any(
                part == ".env" or part.startswith(".env.") for part in parts) or name.startswith(".codex/rules/"):
            errors.append(f"{name}: private configuration must remain untracked")
            continue
        if path.is_symlink() or not path.resolve().is_relative_to(root.resolve()):
            raise ValueError("repository privacy check refuses linked or escaping inputs")
        raw = path.read_bytes()
        if b"\0" in raw:
            continue
        for number, line in enumerate(raw.decode("utf-8", errors="replace").splitlines(), 1):
            for category, pattern in patterns.items():
                matches = list(pattern.finditer(line))
                if category == "machine path" and (name.startswith("tests/") or "/tests/" in name):
                    # Single-component sentinels exercise absolute-path rejection, not host layout.
                    matches = [match for match in matches if not re.fullmatch(r"[A-Z]:/(?:secret|drive)", match.group())]
                if category == "proxy endpoint" and not re.search(r"(?i)proxy|gateway|socks", line):
                    continue  # Loopback application servers are portable, not proxy configuration.
                if category == "proxy endpoint":
                    matches = [match for match in matches if not (urlsplit(match.group()).hostname or "").endswith(".invalid")]
                if matches:
                    errors.append(f"{name}:{number}: {category}")
    if errors:
        raise ValueError("\n".join(errors))


def static_checks(root, names):
    names = set(names)
    if any(name.lower().endswith(".md") and not (root / name).exists() for name in names):
        # A deleted document cannot be opened, so check all remaining authored Markdown
        # for links that still point to it.
        names.update(p.relative_to(root).as_posix() for p in repository_markdown_files(root))
    anchor_cache = {}
    for name in sorted(names):
        path = root / name
        if path.suffix.lower() == ".md":
            if path.exists():
                for error in link_errors(path, name, anchor_cache):
                    raise ValueError(error)
        else:
            check_syntax(path)


def receipt_path(root):
    return root / "cache/checkpoint/receipt.json"


def prepare_hook(root):
    interpreter = Path(sys.executable).as_posix()
    if any(char.isspace() for char in interpreter):
        raise ValueError("native Git hook requires a Python interpreter path without whitespace")
    template = (root / ".githooks/pre-commit").read_bytes().split(b"\n", 1)[1]
    hook = root / "cache/checkpoint/hooks/pre-commit"
    hook.parent.mkdir(parents=True, exist_ok=True)
    hook.write_bytes(f"#!{interpreter}\n".encode("utf-8") + template)
    hook.chmod(0o755)
    return hook


def install_hook(root):
    configured = git(root, "config", "--get", "core.hooksPath", allow_missing=True).decode().strip()
    if configured:
        raise ValueError(f"existing core.hooksPath={configured}; integrate the guard before changing custom hooks")
    prepared = prepare_hook(root)
    directory = Path(git(root, "rev-parse", "--git-path", "hooks").decode().strip())
    directory = directory if directory.is_absolute() else root / directory
    hook = directory / "pre-commit"
    if hook.is_symlink() or directory.is_symlink() or getattr(directory, "is_junction", lambda: False)():
        raise ValueError("refusing to install through a hook-directory/file link")
    content = prepared.read_bytes()
    if hook.exists():
        if hook.read_bytes() != content:
            raise ValueError("existing pre-commit hook differs; integrate it before installation")
        return
    directory.mkdir(parents=True, exist_ok=True)
    hook.write_bytes(content)
    hook.chmod(0o755)


def ensure_hook(root):
    configured = git(root, "config", "--get", "core.hooksPath", allow_missing=True).decode().strip()
    if configured:
        return
    directory = Path(git(root, "rev-parse", "--git-path", "hooks").decode().strip())
    directory = directory if directory.is_absolute() else root / directory
    hook = directory / "pre-commit"
    if not hook.exists():
        install_hook(root)


def advise_source_matches(root, before, files, changed):
    touched = {name for name in changed if language(name)}
    if not touched:
        return

    affected = {language(name) for name in touched}

    def sources(paths):
        for name in sorted(paths):
            if language(name) in affected:
                yield name, (root / name).read_text(encoding="utf-8-sig")

    def originals():
        for name in sorted(touched & before.keys()):
            yield name, git(root, "cat-file", "blob", before[name]["oid"]).decode("utf-8-sig")

    def describe(location):
        path, start, end = location
        return f"{path}:{start}-{end}"

    matches = new_matches(sources(touched & files.keys()), originals(), sources(files.keys() - touched))
    warnings = [f"Possible duplicate ({reason}): {describe(location)} and {describe(owner)}"
                for location, owner, reason in merged(matches)]
    # Keep a broad refactor from burying actual validation failures.
    for warning in warnings[:10]:
        print(warning, file=sys.stderr)
    if len(warnings) > 10:
        path = receipt_path(root).with_name(f"source-matches-{uuid4().hex}.log")
        path.write_text("\n".join(warnings) + "\n", encoding="utf-8")
        print(f"All {len(warnings)} possible duplicates: {path.relative_to(root)}", file=sys.stderr)


class CheckRun:
    """Track command results separately from permission to publish a receipt."""

    def __init__(self, root, files, environment, execute, successes):
        self.root = root
        self.files = files
        self.environment = environment
        self.execute = execute
        self.successes = successes
        self.completed = {}
        self.timings = []

    def run(self, item):
        key = check_key(self.root, item, self.files)
        name = item["name"]
        if key is not None and self.successes.get(key) == item:
            self.reused(name)
            return 0
        self.successes.pop(key, None)
        command = item["command"]
        if command[0] == "python":
            command = [sys.executable, *command[1:]]
        env = {**self.environment, **item["env"]}
        packages = [arg for prev, arg in zip(command, command[1:]) if prev == "-p"] if name == "rust-tests" else []
        if packages:
            status = self.run_packages(name, command[:command.index("-p")], packages, env)
        else:
            before = time.perf_counter()
            status = self.execute(command, cwd=self.root, env=env, label="checkpoint-" + name)
            self.record(name, before, status)
        if not status and name in BUILD_PACKAGES:
            # Bind the outputs just produced to the original source snapshot.
            key = check_key(self.root, item, self.files)
        if not status and key is not None:
            self.completed[key] = item
        return status

    def reused(self, name):
        self.timings.append({"name": name, "seconds": 0, "exit_code": 0, "reused": True})

    def record(self, name, before, status):
        self.timings.append({"name": name, "seconds": time.perf_counter() - before, "exit_code": status})

    def maintain_dev_builds(self):
        target = self.root.resolve() / "target"
        debug = target / "debug"
        paths = (target, debug, *(debug / name for name in (".fingerprint", "build", "deps", "examples", "incremental")))
        if any(path.resolve() != path for path in paths):
            return 0
        stamp = target / ".ntesim-dev.json"
        configuration = {name: item["sha256"] for name, item in self.files.items() if cargo_configuration(name)}
        if not configuration:
            return 0
        signature = hashlib.sha256(json.dumps(configuration, sort_keys=True).encode()).hexdigest()
        previous = load_json_object(stamp)
        if previous.get("signature") == signature:
            return 0
        if debug.is_dir() and re.fullmatch("[0-9a-f]{64}", str(previous.get("signature"))):
            if time.time() - stamp.stat().st_mtime < DEV_CLEAN_INTERVAL:
                return 0
            # Keep Cargo in charge of locking and identifying workspace outputs.
            before = time.perf_counter()
            status = self.execute(
                [sys.executable, "tools/cargo.py", "clean", "--workspace", "--profile", "dev", "--locked", "--offline"],
                cwd=self.root, env={**self.environment, "CARGO_BUILD_BUILD_DIR": str(target)}, label="checkpoint-dev-clean")
            self.record("dev-clean", before, status)
            if status:
                return status
        target.mkdir(exist_ok=True)
        save_json(stamp, {"signature": signature})
        return 0

    def run_packages(self, name, base, packages, env):
        pending = {}
        command = list(base)
        for pkg in packages:
            key = package_check_key(self.root, pkg, self.files)
            success = {"package": pkg, "status": "pass"}
            if self.successes.get(key) != success:
                pending[key] = success
                command.extend(("-p", pkg))
        if not pending:
            self.reused(name)
            return 0
        before = time.perf_counter()
        status = self.execute(command, cwd=self.root, env=env, label="checkpoint-" + name)
        if not status:
            # save_successes rechecks each package against the final input snapshot.
            self.completed.update(pending)
        self.record(name, before, status)
        return status

    def save_successes(self, cache_path, after):
        for key, item in self.completed.items():
            current = (package_check_key(self.root, item["package"], after)
                       if item.get("status") == "pass" and "package" in item
                       else check_key(self.root, item, after))
            if current == key:
                self.successes[key] = item
        save_json(cache_path, self.successes)


def run_checkpoint(root, extra=(), execute=run_logged, *, fresh=False, full=False, wasm_smoke=False):
    ensure_hook(root)
    receipt = receipt_path(root)
    receipt.parent.mkdir(parents=True, exist_ok=True)
    receipt.unlink(missing_ok=True)
    environment = check_environment(root)
    for key in ("TEMP", "TMP", "LOCALAPPDATA") if os.name == "nt" else ("TEMP", "TMP"):
        Path(environment[key]).mkdir(parents=True, exist_ok=True)
    head = head_id(root)
    files = worktree_files(root)
    baseline = head_files(root, head)
    changed = changed_files(baseline, tree_files(files))
    try:
        advise_source_matches(root, baseline, files, changed)
    except Exception as error:
        # Source scanning is advisory even on malformed inputs.
        print(f"Duplicate scan incomplete ({type(error).__name__})", file=sys.stderr)
    if not changed and not full and not wasm_smoke:
        raise ValueError("no changes to validate")
    commands = (full_check_plan(root, changed) if full else
                check_plan(root, changed, wasm_smoke=wasm_smoke) if wasm_smoke else
                check_plan(root, changed)) + list(extra)
    cache_path = receipt.with_name("successes.json")
    successes = {} if fresh else load_json_object(cache_path)
    if fresh:
        save_json(cache_path, successes)
    run = CheckRun(root, files, environment, execute, successes)
    started = time.perf_counter()
    status = 0
    maintain = any(item["name"] == "native-build" for item in commands)
    try:
        for item in commands:
            if maintain and item["name"] in ("rust-tests", "native-build"):
                maintain = False
                status = run.maintain_dev_builds()
                if status:
                    break
            status = run.run(item)
            if status:
                break
    finally:
        receipt.with_name("timings.json").write_text(json.dumps({
            "head": head, "checks": run.timings, "seconds": time.perf_counter() - started,
        }, indent=2) + "\n", encoding="utf-8")
    after = worktree_files(root)
    run.save_successes(cache_path, after)
    differences = changed_files(files, after)
    if head_id(root) != head or differences:
        raise ValueError("inputs changed during checks: " + (", ".join(differences[:10]) or "HEAD")
                         + "; rerun python tools/checkpoint.py run")
    if status:
        return status
    result = {"version": VERSION, "root": str(root.resolve()), "head": head, "files": files,
              "checks": [{**item, "exit_code": 0} for item in commands]}
    save_json(receipt, result)
    return 0


def verify_checkpoint(root):
    head = head_id(root)
    indexed = index_files(root)
    if indexed == head_files(root, head):
        return
    receipt = receipt_path(root)
    if not receipt.is_file():
        raise ValueError("no successful checkpoint receipt; run python tools/checkpoint.py run")
    saved = json.loads(receipt.read_text(encoding="utf-8"))
    files = worktree_files(root)
    if saved.get("version") != VERSION or saved.get("root") != str(root.resolve()) or saved.get("head") != head:
        raise ValueError("checkpoint belongs to another revision/worktree; rerun python tools/checkpoint.py run")
    if saved.get("files") != files:
        raise ValueError("checkpoint inputs changed; rerun python tools/checkpoint.py run")
    differences = changed_files(indexed, tree_files(files))
    if differences:
        raise ValueError("staged tree differs from tested files; stage the tested changes or isolate unrelated work: "
                         + ", ".join(differences[:10]))
    changed = changed_files(head_files(root, head), indexed)
    required = check_plan(root, changed)
    completed = saved.get("checks", [])
    if any(not any(covers_check(value, item) for value in completed) for item in required) or any(
            item.get("exit_code") != 0 for item in completed):
        raise ValueError("required checks are missing/failed; rerun python tools/checkpoint.py run")


def extra_checks(path):
    values = json.loads(Path(path).read_text(encoding="utf-8"))
    if not isinstance(values, list):
        raise ValueError("extra checks must be a JSON array of command argument arrays")
    result = []
    for index, command in enumerate(values):
        if not isinstance(command, list) or not command or any(not isinstance(arg, str) or not arg for arg in command):
            raise ValueError("each extra check must be a nonempty array of literal arguments")
        result.append(check(f"extra-{index}", command))
    return result


def main():
    parser = argparse.ArgumentParser(description="Validate current files and guard commits with a fresh checkpoint receipt.")
    sub = parser.add_subparsers(dest="mode", required=True)
    plan = sub.add_parser("plan")
    plan.add_argument("--wasm-smoke", action="store_true", help="include the milestone WASM/Worker API smoke check")
    run = sub.add_parser("run")
    run.add_argument("--extra-checks", help="JSON file containing additional command argument arrays")
    run.add_argument("--fresh", action="store_true", help="execute every selected check without reusing successes")
    run.add_argument("--full", action="store_true", help="select the complete regression boundary, including workspace/browser")
    run.add_argument("--wasm-smoke", action="store_true", help="include the milestone WASM/Worker API smoke check")
    sub.add_parser("verify")
    sub.add_parser("prepare-hook")
    sub.add_parser("install-hook")
    sub.add_parser("privacy")
    static = sub.add_parser("static")
    static.add_argument("paths", nargs="+")
    syntax = sub.add_parser("syntax")
    syntax.add_argument("paths", nargs="+")
    links = sub.add_parser("check-links")
    links.add_argument("paths", nargs="*", default=None)
    args = parser.parse_args()
    try:
        if args.mode == "plan":
            head = head_id(ROOT)
            changed = changed_files(head_files(ROOT, head), tree_files(worktree_files(ROOT)))
            print(json.dumps({"changed": changed, "checks": check_plan(ROOT, changed, wasm_smoke=args.wasm_smoke)}, indent=2))
        elif args.mode == "run":
            limit_cpus()
            receipt_path(ROOT).unlink(missing_ok=True)
            return run_checkpoint(ROOT, extra_checks(args.extra_checks) if args.extra_checks else (),
                                  fresh=args.fresh, full=args.full, wasm_smoke=args.wasm_smoke)
        elif args.mode == "verify":
            verify_checkpoint(ROOT)
        elif args.mode == "prepare-hook":
            prepare_hook(ROOT)
        elif args.mode == "install-hook":
            install_hook(ROOT)
        elif args.mode == "privacy":
            privacy_checks(ROOT)
        elif args.mode == "syntax":
            syntax_checks(ROOT, args.paths)
        elif args.mode == "check-links":
            check_links(ROOT, args.paths)
        else:
            static_checks(ROOT, args.paths)
    except (OSError, ValueError, KeyError, TypeError) as error:
        print(f"ntesim checkpoint: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
