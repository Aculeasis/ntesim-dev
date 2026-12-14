"""Advisory source matches. Compare occurrence counts, independent of paths and layout."""
import ast
from collections import Counter, defaultdict
from io import StringIO
from pathlib import Path
import re
import tokenize


LANGUAGES = {".rs": "rust", ".py": "python", ".css": "css",
             **dict.fromkeys((".ts", ".tsx", ".mts", ".js", ".mjs"), "js")}
KEYWORDS = frozenset("""
    as async await break case catch class const continue def else enum except export false
    finally fn for from function if impl import in let loop match mod mut new None null
    of pub raise ref return self static struct super switch this throw trait true try
    type typeof undefined use var where while with yield
""".split())
WINDOW = 72
# Preserve literal boundaries, including Rust lifetimes vs character literals.
COMMON = r'(?P<string>"(?:[^"\\]|\\.)*"|\x27(?:[^\x27\\\n]|\\.)\x27)|(?P<word>[\w$]+)|(?P<op>\S)'
BLOCK = r'/\*.*?\*/'
C_STYLE = r'(?P<comment>//[^\n]*|' + BLOCK + r')|'
QUOTED = r"(?P<quoted>'(?:[^'\\]|\\.)*'|`(?:[^`\\]|\\.)*`)|"
LEXERS = {
    "rust": re.compile(C_STYLE + r'(?P<raw>b?r(?P<marks>\#*)".*?"(?P=marks))|' + COMMON, re.S),
    "js": re.compile(C_STYLE + QUOTED + COMMON, re.S),
    "css": re.compile('(?P<comment>' + BLOCK + ')|' + QUOTED + COMMON, re.S),
}


def language(path):
    if path.startswith(("web/src/generated/", "target/", "cache/", "reviews/", ".agents/")):
        return None
    return LANGUAGES.get(Path(path).suffix)


def tokens(lang, text):
    if lang == "python":
        for token in tokenize.generate_tokens(StringIO(text).readline):
            if token.type in (tokenize.NAME, tokenize.NUMBER, tokenize.STRING, tokenize.OP):
                yield token.string, token.start[0], token.end[0]
        return
    line = 1
    end = 0
    for match in LEXERS[lang].finditer(text):
        line += text.count("\n", end, match.start())
        end = match.end()
        last = line + text.count("\n", match.start(), end)
        if match.lastgroup != "comment":
            yield match[0], line, last
        line = last


def rust_diagnostic(words, i):
    """Recognize leading messages in Err(...), Err(builder(...)) and panic sites."""
    if i < 2 or words[i - 1] != "(" or words[i + 1:i + 4] == (")", "=", ">"):
        return False
    callee = i - 3 if words[i - 2] == "!" else i - 2
    if callee >= 0 and words[callee] in ("Err", "expect", "panic"):
        return True
    return callee >= 2 and words[callee - 2:callee] == ("Err", "(")


def js_properties(words):
    """Keep object keys and scalar data, but not parameter names or ternary operands."""
    stack = []
    for i, word in enumerate(words):
        if word in ("(", "[", "{"):
            stack.append(word)
        elif word in (")", "]", "}") and stack:
            stack.pop()
        elif word == ":" and i and (not stack or stack[-1] == "{"):
            # A statement window can start at the first key inside the object.
            if i > 1 and words[i - 2] not in ("{", ","):
                continue
            yield i - 1
            value = i + 1
            if value < len(words) and words[value] == "-":
                value += 1
            if value < len(words) and (words[value][0] in "\"'`" or words[value][0].isdigit()):
                yield value


def js_identity(words, i, names):
    """Keep selectors and operation identities distinct from local bindings."""
    word = words[i]
    prev = words[i - 1] if i else ""
    following = words[i + 1] if i + 1 < len(words) else ""
    if not word.isidentifier():
        return prev == "[" and (word[0] in "\"'`" or word[0].isdigit())
    if prev == ".":
        return True
    # A JSX tag can follow an expression boundary. Keep comparisons like
    # `left < right` eligible for renaming on both sides.
    if prev == "<" and (i == 1 or words[i - 2] in ("return", "(", "[", "{", "=", ">", "?", ":", ",")):
        return True
    if i >= 2 and words[i - 2:i] == ("<", "/"):
        return True
    # Retain external callees, but allow a declared callback to be renamed.
    return following == "(" and prev != "function" and word not in names


def match_key(lang, words):
    names = {}
    shape = []
    properties = set(js_properties(words)) if lang == "js" and ":" in words else ()
    for i, word in enumerate(words):
        # A different field or qualified operation is not a renamed local.
        if lang == "js" and (i in properties or js_identity(words, i, names)):
            if word[0].isdigit():
                word = word.replace("_", "")
        elif word.isidentifier() and word not in KEYWORDS:
            qualified = lang == "rust" and (
                (i >= 1 and words[i - 1] == ".") or (i >= 2 and words[i - 2:i] == (":", ":"))
            )
            if not qualified:
                word = names.setdefault(word, len(names))
        elif word[0].isdigit():
            word = word.replace("_", "") if lang == "rust" else "#number"
        elif word[0] in "\"'`" or '"' in word:
            # Rust literals identify fixture inputs, field keys and expected results.
            # A reworded diagnostic still belongs to the same validation logic.
            if lang != "rust":
                word = "#string"
            elif rust_diagnostic(words, i):
                word = "#diagnostic"
        shape.append(word)
    return lang, tuple(shape)


def rust_body_start(chunk):
    brackets = 0
    for start, word in enumerate(chunk):
        brackets += (word == "[") - (word == "]")
        if word == ";" and not brackets:  # Trait method without a body.
            return None
        if word == "{" and not brackets:
            return start
    return None


def rust_forwards_conversion(args):
    """Recognize a single converted argument at the end of a delegate."""
    match args:
        case [target, ":", ":", "from", "(", value, ")", *tail] | [value, "as", target, *tail]:
            simple = value.isidentifier() and target.isidentifier()
        case [value, ".", "into", "(", ")", *tail]:
            simple = value.isidentifier()
        case _:
            return False
    if tail[:1] == [","]:
        tail = tail[1:]
    return simple and tail in ([")", "}"], [")", ";", "}"])


def rust_has_logic(body):
    """Look past the signature for computation, control flow or multiple calls."""
    # A relative delegate can also short-circuit before a simple fallback
    # (e.g. accept a handled input, otherwise compare it with one enum variant).
    guarded = body[:2] == ["if", "super"] and "{" in body and body[body.index("{") - 1] == "?"
    calls = 0
    for i, word in enumerate(body):
        if guarded and i == 0:
            continue
        prev = body[i - 1] if i else ""
        if guarded and word == "=" and (prev == "=" or body[i + 1:i + 2] == ["="]):
            continue
        if word in ("if", "match", "let", "for", "while", "loop", "as", "await"):
            return True
        if word in ("+", "-", "*", "/", "%", "<", ">", "=", "!", "|", "^"):
            return True
        if word == "&" and (prev.isidentifier() or prev in (")", "]")) and prev != "return":
            return True
        if word == "(" and prev.isidentifier() and prev not in ("Some", "Ok", "return", "default"):
            calls += 1
            if calls >= 2:
                return True
            if rust_forwards_conversion(body[i + 1:]):
                return False
    return False


def group_end(chunk, start, opening, closing):
    """Return the index after a balanced group, capped at the window end."""
    depth = 0
    for i in range(start, len(chunk)):
        depth += (chunk[i] == opening) - (chunk[i] == closing)
        if chunk[i] == closing and not depth:
            return i + 1
    return len(chunk)


def js_body_start(chunk):
    """Skip destructured parameters, defaults and inline object types."""
    start = group_end(chunk, 0, "(", ")")
    if chunk[start:start + 2] == [":", "{"]:
        start = group_end(chunk, start + 1, "{", "}")
    for i in range(start, len(chunk)):
        if chunk[i] == ";":  # TypeScript overload without a body.
            return None
        if chunk[i] == "{":
            return i
    return None


def rust_pattern_lists(words):
    """Yield the bounds of Rust alternative patterns, excluding guards and bodies."""
    # Only separators at the pattern's own depth count. A comma in a tuple
    # or struct does not start a new arm.
    stack = []
    start = 0
    last_bar = -1
    guard = None
    in_matches = False
    for i, word in enumerate(words):
        following = words[i + 1] if i + 1 < len(words) else ""
        if word in ("(", "[", "{"):
            stack.append((start, guard, in_matches))
            in_matches = i >= 2 and words[i - 2:i] == ["matches", "!"]
            start, guard = i + 1, None
        elif word == "|":
            # Include nested alternatives such as Some(A | B), but not ||.
            if i and words[i - 1] != "|" and following != "|":
                last_bar = i
        elif word == "if":
            # A closure in the guard can contain its own bars.
            guard = i, last_bar
        elif word in (",", ";", "let", "=", ")", "]", "}"):
            closing = word in (")", "]", "}")
            arrow = word == "=" and following == ">"
            binding = word == "=" and start > 0 and words[start - 1] == "let"
            predicate = in_matches and words[start - 1] == "," and (closing or word == ",")
            end, bar = guard or (i, last_bar)
            if (arrow or binding or predicate) and start < bar < end - 1:
                yield start, end
            if closing and stack:
                start, guard, in_matches = stack.pop()
                # Block arms need no trailing comma. Struct patterns can
                # continue with an alternative, guard or arrow.
                if word == "}" and following not in ("|", "=", "if"):
                    start, guard = i + 1, None
            elif word != "=" or arrow or binding:
                start, guard = i + 1, None


def spans(path, text, anchors=None):
    """Index overlapping statement windows and smaller function definitions."""
    lang = language(path)
    if lang is None:
        return
    stream = list(tokens(lang, text))
    original = words = [token[0] for token in stream]
    offsets = None
    if lang == "rust" and "|" in words:
        # Count each list once for window placement. Compare all of its
        # original tokens so renamed bindings and exact locations survive.
        inside = {i for start, end in rust_pattern_lists(words) for i in range(start + 1, end)}
        if inside:
            offsets = [i for i in range(len(words) + 1) if i not in inside]
            words = [original[i] for i in offsets[:-1]]
    if lang == "python":
        ends = {node.lineno: node.end_lineno for node in ast.walk(ast.parse(text))
                if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef))}
    last_end = {}
    for i, word in enumerate(words):
        definition = word in ("fn", "def", "function")
        if not definition and i and words[i - 1] not in (";", "{", "}") and word not in ("let", "const", "if", "return"):
            continue
        if lang == "css" and words[i:i + 2] == ["@", "import"]:
            continue
        chunk = words[i:i + WINDOW]
        if definition:
            if lang == "python":
                end = ends[stream[i][1]]
                while stream[i + len(chunk) - 1][1] > end:
                    chunk.pop()
            else:
                start = js_body_start(chunk) if lang == "js" else rust_body_start(chunk)
                if start is None:
                    continue
                # Give the implementation its own window even with a long signature.
                chunk = words[i:i + start + 1 + WINDOW]
                chunk = chunk[:group_end(chunk, start, "{", "}")]
                if lang == "rust" and not rust_has_logic(chunk[start + 1:]):
                    continue
        # Do not let coincidental adjacency of imports and signatures create
        # new copies when a helper between them is removed.
        if not definition and lang != "css" and any(
            boundary in chunk for boundary in ("fn", "def", "function", "import", "use")
        ):
            continue
        if not definition and len(chunk) < WINDOW:
            continue
        if lang == "rust" and not definition and ("mod" in chunk or chunk.count("const") > 1):
            continue
        first, end = i, i + len(chunk)
        if offsets:
            first, end = offsets[first], offsets[end]
            chunk = original[first:end]
        if definition and len(chunk) < 16:
            continue
        chunk = tuple(chunk)
        if anchors is not None and match_key(lang, chunk[:10]) not in anchors:
            continue
        key = match_key(lang, chunk)
        # A sliding window cannot be a second copy of its own suffix. Count
        # disjoint occurrences by token offsets, even on a single source line.
        if first < last_end.get(key, 0):
            continue
        last_end[key] = end
        location = (path, stream[first][1], stream[end - 1][2])
        yield key, location, chunk


def split_members(items, old):
    """Match unchanged occurrences before moves, then account for renames."""
    retained = []
    candidates = []
    for location, words in items:
        member = location[0], words
        if old[member]:
            old[member] -= 1
            retained.append((location, words))
        else:
            candidates.append((location, words))

    remaining = Counter()
    for (_, words), count in old.items():
        remaining[words] += count
    unmatched = []
    for location, words in candidates:
        if remaining[words]:
            remaining[words] -= 1
            retained.append((location, words))
        else:
            unmatched.append((location, words))
    renamed = remaining.total()
    return retained + unmatched[:renamed], unmatched[renamed:]


def new_matches(changed, previous, unchanged):
    """Inputs yield (path, source) pairs. Only grow the index for changed spans."""
    current = defaultdict(list)
    for path, text in changed:
        for key, location, words in spans(path, text):
            current[key].append((location, words))
    if not current:
        return
    previous_members = defaultdict(Counter)
    for path, text in previous:
        for key, _, words in spans(path, text):
            if key in current:
                previous_members[key][path, words] += 1

    added = {}
    owners = {}
    for key, items in current.items():
        old = previous_members[key]
        if len(items) <= old.total():
            continue
        retained, added[key] = split_members(items, old)
        if retained:
            owners[key] = retained[0]
    if not added:
        return
    # Reject unrelated windows by punctuation and keyword shape before renaming.
    anchors = {match_key(lang, words[:10]) for (lang, _), items in added.items()
               for _, words in items[:1]}
    for path, text in unchanged:
        for key, location, words in spans(path, text, anchors):
            if key in added:
                owners.setdefault(key, (location, words))
    for key, items in added.items():
        # If both copies are new, compare the second with the first.
        owner, original = owners.get(key, items[0])
        copies = items if key in owners else items[1:]
        for location, words in copies:
            yield location, owner, "identical tokens" if words == original else "same structure after renaming"


def merged(matches):
    """Coalesce adjacent windows for the same two occurrences."""
    last = None
    for a, b, reason in sorted(matches, key=lambda match: (match[0][0], match[1][0], match[0][1], match[1][1])):
        if last:
            x, y, why = last
            if (a[0] == x[0] and b[0] == y[0] and x[1] <= a[1] <= x[2]
                    and y[1] <= b[1] <= y[2]):
                last = ((x[0], x[1], max(x[2], a[2])), (y[0], y[1], max(y[2], b[2])),
                        why if why == reason else "overlapping token matches")
                continue
            yield last
        last = (a, b, reason)
    if last:
        yield last
