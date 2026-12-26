"""Read replay resource IDs from the Rust character sources for translation review."""
import json
from pathlib import Path
import re
import subprocess
import sys

from content_boundary import closing, production_tokens


CHARACTERS = Path("crates/content/src/characters")
HOOKS = {"resources", "fractional_resources", "exact_resource"}


def literal(token):
    match = re.fullmatch(r'(?:r#*)?"([a-zA-Z0-9_.-]+)"', token)
    if not match:
        raise ValueError(f"expected a literal resource ID, found {token!r}")
    return match[1]


def counter_ids(body):
    """Read each arm of the public counter table, including multiline slices."""
    for i, token in enumerate(body):
        if token != "=" or body[i + 1] != ">":
            continue
        if body[i + 2:i + 4] != ["&", "["]:
            raise ValueError("expected a counter slice after =>")
        for item in body[i + 4:closing(body, i + 3)]:
            if item != ",":
                yield literal(item)


def pair_ids(body, start):
    if body[start] != "[":
        raise ValueError("expected an array of resource pairs")
    j = start + 1
    while body[j] != "]":
        if body[j] != "(":
            raise ValueError("expected a (resource ID, pool) pair")
        yield literal(body[j + 1])
        j = closing(body, j) + 1
        if body[j] == ",":
            j += 1


def exact_id(body):
    # Some(("id", pool)) or .map(|pool| ("id", pool))
    for i, token in enumerate(body):
        if token != "(" or body[i + 2:i + 3] != [","]:
            continue
        direct = body[i - 2:i] == ["Some", "("]
        mapped = body[i - 5:i - 2] == ["map", "(", "|"] and body[i - 1] == "|"
        if (direct or mapped) and closing(body, i) == len(body) - 2:
            return literal(body[i + 1])
    raise ValueError("expected an exact resource pair")


def pool_ids(body):
    """Only take keys in summary map constructors and writes, never arbitrary IDs."""
    returned = {body[i + 2] for i in range(len(body) - 3)
                if body[i:i + 2] == ["Ok", "("] and body[i + 3] == ")"}
    if body and body[-1].isidentifier():
        returned.add(body[-1])
    if "out" in body:
        returned.add("out")
    loop_writes = set()
    for i, token in enumerate(body):
        if token in ("write_resources", "write_exact_resource"):
            if body[i + 1:i + 4] != ["(", "out", ","]:
                continue
            if token == "write_resources":
                yield from pair_ids(body, i + 4)
            else:
                yield literal(body[i + 4])
        # Chiz updates the output map in a loop over optional pools.
        if token == "for" and body[i + 1] == "(" and body[i + 5:i + 8] == [")", "in", "["]:
            block = closing(body, i + 7) + 1
            for j in range(block, closing(body, block)):
                if body[j:j + 5] == ["out", ".", "insert", "(", body[i + 2]]:
                    yield from pair_ids(body, i + 7)
                    loop_writes.add(j + 2)
        if token in ("insert", "entry") and body[i - 1] == "." and body[i + 1] == "(":
            if i in loop_writes:
                continue
            if returned and body[i - 2] not in returned:
                continue
            yield literal(body[i + 2])
        if token != "from" or body[i - 1] != "::" or body[i + 1:i + 3] != ["(", "["]:
            continue
        start = i - 2
        while start >= 2 and body[start - 1] == "::":
            start -= 2
        if returned and start >= 2 and body[start - 1] == "=" and body[start - 2] not in returned:
            continue
        yield from pair_ids(body, i + 2)


def blocks(tokens):
    """Visit direct items only, leaving nested functions and macro templates opaque."""
    start = i = 0
    while i < len(tokens):
        if tokens[i] == "{":
            end = closing(tokens, i)
            yield tokens[start:i], tokens[i + 1:end]
            start = end + 1
            i = end
        elif tokens[i] in ("(", "["):
            i = closing(tokens, i)
        elif tokens[i] == ";":
            start = i + 1
        i += 1


def functions(tokens, names):
    for header, body in blocks(tokens):
        if "fn" in header and (name := header[header.index("fn") + 1]) in names:
            yield name, body


def hooks(tokens):
    for header, body in blocks(tokens):
        if "mod" in header:
            yield from hooks(body)
        elif header[:1] == ["impl"]:
            if "for" in header and header[header.index("for") - 1] == "OwnerState":
                yield from functions(body, HOOKS)
            elif header[-1] == "RuntimeState":
                yield from functions(body, {"inspection_counters"})


def delegated_summary(path, body, sources):
    # Owner hooks can return super::module::summary(self) or super::summary(self).
    call = "".join(body)
    match = re.match(r"super::(?:(\w+)::)?(\w+)\(self[,)]", call)
    if not match:
        raise ValueError("unrecognized resource map or summary call")
    module, name = match.groups()
    helper = path.with_name((module or "mod") + ".rs")
    tokens = production_tokens(sources.get(helper, ""), literals=True)
    matches = list(functions(tokens, {name}))
    if len(matches) != 1:
        raise ValueError(f"cannot resolve {helper} ({name})")
    return helper, name, matches[0][1]


def inventory(sources):
    ids = {}
    counters = False
    pools = False
    for path, source in sources.items():
        try:
            if "OwnerState" not in source and "inspection_counters" not in source:
                continue
            for name, body in hooks(production_tokens(source, literals=True)):
                origin = path
                if name == "inspection_counters":
                    keys = set(counter_ids(body))
                    if not keys:
                        raise ValueError("no inspection counters found")
                    counters = True
                elif name == "exact_resource":
                    keys = {exact_id(body)}
                    pools = True
                else:
                    if "".join(body) in ("Default::default()", "Ok(Default::default())"):
                        continue
                    keys = set(pool_ids(body))
                    if not keys:
                        origin, name, body = delegated_summary(path, body, sources)
                        keys = set(pool_ids(body))
                    if not keys:
                        raise ValueError(f"cannot identify pool keys in {origin} ({name})")
                    pools = True
                for key in sorted(keys):
                    ids.setdefault(key, f"{origin.as_posix()} ({name})")
        except (ValueError, IndexError) as error:
            raise ValueError(f"{path}: {error}") from error
    if not counters or not pools:
        raise ValueError("expected both inspection_counters and resource pools")
    return ids


def sources():
    files = subprocess.check_output([
        "git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", str(CHARACTERS)
    ])
    paths = map(Path, files.decode("utf-8").split("\0"))
    return {path: path.read_text(encoding="utf-8")
            for path in paths if path.suffix == ".rs" and path.is_file()}


if __name__ == "__main__":
    try:
        print(json.dumps(inventory(sources())))
    except ValueError as error:
        sys.exit(f"Review Rust replay resource extraction: {error}")
