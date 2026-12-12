"""Cargo edges shared by architecture checks and affected-package selection."""
import tomllib


def dependencies(manifest, workspace):
    """Include every target and feature, even when inactive on the checking host."""
    for group in (manifest, *manifest.get("target", {}).values()):
        for section in ("dependencies", "dev-dependencies", "build-dependencies"):
            for name, spec in group.get(section, {}).items():
                if isinstance(spec, dict) and spec.get("workspace"):
                    spec = workspace[name]
                yield spec.get("package", name) if isinstance(spec, dict) else name


def package_graph(root):
    """Map crate directories to package names and packages to direct dependencies."""
    manifest = root / "Cargo.toml"
    workspace = tomllib.loads(manifest.read_text(encoding="utf-8")) if manifest.is_file() else {}
    inherited = workspace.get("workspace", {}).get("dependencies", {})
    packages = {}
    edges = {}
    for path in (root / "crates").glob("*/Cargo.toml"):
        crate = tomllib.loads(path.read_text(encoding="utf-8"))
        name = crate["package"]["name"]
        packages[path.parent.name] = name
        edges[name] = set(dependencies(crate, inherited))
    return packages, edges
