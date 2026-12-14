"""Shared file parsers for checkpoint and the interactive CLI."""
import json
import os
from pathlib import Path
import re
import tomllib
from urllib.parse import unquote, urlsplit


def check_syntax(path: Path):
    text = path.read_text(encoding="utf-8-sig")
    if path.suffix == ".json":
        json.loads(text)
    elif path.suffix == ".toml":
        tomllib.loads(text)


def without_fences(text: str) -> str:
    return re.sub(r"^(`{3,}|~{3,}).*?^\1\s*$", "", text, flags=re.MULTILINE | re.DOTALL)


def markdown_anchors(text: str) -> set[str]:
    text = without_fences(text)
    anchors = set(re.findall(r'^<a id="([a-z0-9-]+)"></a>$', text, re.MULTILINE))
    counts = {}
    for heading in re.findall(r"^#{1,6}\s+(.+?)\s*#*\s*$", text, re.MULTILINE):
        slug = re.sub(r"[^\w\- ]", "", heading.lower()).replace(" ", "-")
        count = counts.get(slug, 0)
        anchors.add(slug + (f"-{count}" if count else ""))
        counts[slug] = count + 1
    return anchors


def repository_markdown_files(root: Path) -> list[Path]:
    excluded = {"cache", ".cache", ".git", "node_modules", "target"}
    results = []
    for directory, children, files in os.walk(root):
        children[:] = [child for child in children if child not in excluded]
        for filename in files:
            if filename.lower().endswith(".md"):
                results.append((Path(directory) / filename))
    return sorted(results)


def link_errors(path: Path, rel: str, anchor_cache: dict[Path, set[str]], *, read_error="anchor target"):
    text = without_fences(path.read_text(encoding="utf-8-sig"))
    for link in re.findall(r"!?\[[^\]]*\]\(([^\n]+?)\)", text):
        destination = link[1:link.find(">")] if link.startswith("<") else link.split()[0]
        parsed = urlsplit(destination)
        if parsed.scheme or parsed.netloc:
            continue
        target = (path.parent / unquote(parsed.path)).resolve() if parsed.path else path
        if not target.exists():
            yield f"{rel}: missing local link target {destination}"
            continue
        if parsed.fragment and target.suffix.lower() == ".md":
            if target not in anchor_cache:
                try:
                    anchor_cache[target] = markdown_anchors(target.read_text(encoding="utf-8"))
                except OSError as e:
                    yield f"{rel}: cannot read {read_error} {destination}: {e}"
                    continue
            if unquote(parsed.fragment) not in anchor_cache[target]:
                yield f"{rel}: missing local anchor {destination}"


def markdown_errors(root: Path, paths=None, *, read_error="anchor target"):
    documents = [root / p for p in paths if Path(p).suffix.lower() == ".md"] if paths else repository_markdown_files(root)
    anchor_cache = {}
    for path in sorted(documents):
        if not path.exists():
            continue
        rel = path.relative_to(root).as_posix() if path.is_relative_to(root) else str(path)
        try:
            yield from link_errors(path, rel, anchor_cache, read_error=read_error)
        except OSError as error:
            yield f"{rel}: failed to read: {error}"
