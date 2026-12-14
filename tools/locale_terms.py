"""Print Studio names resolved from two local Game.locres JSON exports."""
import json
import sys
from pathlib import Path


def load(path):
    return json.loads(Path(path).read_text(encoding="utf-8-sig"))


def terms(source, target):
    generated = Path(__file__).resolve().parents[1] / "web/src/generated"
    names = load(generated / "names.json")
    catalog = load(generated / "catalog.json")
    for group, table in (
        ("characters", "ST_Player"),
        ("abilities", "*_SkillDes"),
        ("weapons", ""),
        ("sets", "ST_Equipment"),
    ):
        index = {}
        abilities = {}
        for namespace, entries in source.items():
            if namespace != table and not (group == "abilities" and namespace.lower().endswith("_skilldes")):
                continue
            for key, name in entries.items():
                value = target.get(namespace, {}).get(key)
                # Different forms can share an English catalog title. The client's
                # ability ID distinguishes them even when one translation is missing.
                if group == "abilities" and key.endswith("_name"):
                    abilities.setdefault(key.removesuffix("_name"), set()).add(value)
                if value:
                    index.setdefault(name.strip(' "').casefold(), set()).add(value)
        result = {}
        for uid, name in (names if group in names else catalog)[group].items():
            matches = abilities.get(uid, index.get(name.casefold(), set()))
            if len(matches) == 1 and all(matches):
                result[uid] = next(iter(matches))
            else:
                print(f"Review {uid} ({name}) {sorted(filter(None, matches))}", file=sys.stderr)
        yield group, result


if __name__ == "__main__":
    english, translated = sys.argv[1:]
    print(json.dumps(dict(terms(load(english), load(translated))), ensure_ascii=False, indent=2))
