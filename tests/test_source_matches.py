from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
from source_matches import new_matches, rust_pattern_lists, tokens


class SourceMatchTests(unittest.TestCase):
    def test_rust_alternative_lists_are_not_independent_copies(self):
        for variant in ["Kind::V{} {{ .. }}", "pkg::Kind::V{}(_)", "Kind::V{}"]:
            shared = "\n | ".join(variant.format(i) for i in range(24))
            for expr in [
                "match input { PATTERN => true, _ => false }",
                "match input { Some(PATTERN) if rows.any(|r| r.ready()) => true, _ => false }",
                "matches!(input, PATTERN,)",
                "if let PATTERN = input { accept() }",
                "while let PATTERN = input { break; }",
            ]:
                with self.subTest(variant=variant, expr=expr):
                    body = expr.replace("PATTERN", f"Kind::First | {shared} | Kind::Last")
                    source = "fn check(input: Kind) { " + body + " }"
                    other = source.replace("Kind::First", "Kind::Before").replace("Kind::Last", "Kind::After")
                    self.assertEqual(list(new_matches([("b.rs", other)], [], [("a.rs", source)])), [])

    def test_rust_long_selectors_keep_the_guard_and_result_in_view(self):
        patterns = " | ".join(f"Event::V{i} {{ .. }}" for i in range(20))
        source = ("fn check(input: Event) { match input { " + patterns +
                  " if input.ready() => input.commit(), _ => () } }")
        owner = [("a.rs", source)]
        renamed = source.replace("input", "event")
        for old, new in [("ready", "pending"), ("commit", "cancel"), ("V19", "Extra")]:
            with self.subTest(old=old):
                changed = renamed.replace(old, new)
                self.assertEqual(list(new_matches([("b.rs", changed)], [], owner)), [])
        self.assertTrue(list(new_matches([("b.rs", renamed)], [], owner)))

    def test_rust_pattern_windows_preserve_renamed_bindings_and_adjacent_logic(self):
        patterns = " | ".join(f"Kind::V{i} {{ value, .. }}" for i in range(16))
        source = ("fn run(input: Kind) { match input { Kind::Skip => { input.log(); }\n"
                  + patterns + " => { state.check(value); state.commit(value); } } }")
        owner = [("a.rs", source)]
        renamed = source.replace("value", "amount")
        self.assertIn((("copy.rs", 1, 2), ("a.rs", 1, 2), "same structure after renaming"),
                      list(new_matches([("copy.rs", renamed)], [], owner)))
        for operation in ["log", "commit"]:
            changed = renamed.replace(operation, "cancel")
            self.assertEqual(list(new_matches([("other.rs", changed)], [], owner)), [])

    def test_rust_logical_or_and_closures_are_not_pattern_lists(self):
        source = """fn run(input: Kind) {
    if input.ready() || input.active() { input.commit(); }
    if input.finished() { call(input, |value| if value > 0 { value } else { 0 }); }
}"""
        copy = source.replace("input", "event").replace("value", "amount")
        self.assertTrue(list(new_matches([("b.rs", copy)], [], [("a.rs", source)])))
        self.assertEqual(list(rust_pattern_lists([w for w, _, _ in tokens("rust", source)])), [])

    def test_rust_guard_does_not_absorb_the_previous_match(self):
        source = """match input { A | B => { run(); } C | D if ready => skip(), _ => () }
if active { finish(); }"""
        words = [w for w, _, _ in tokens("rust", source)]
        self.assertEqual([words[a:b] for a, b in rust_pattern_lists(words)],
                         [["A", "|", "B"], ["C", "|", "D"]])

    def test_rust_bitwise_expressions_and_copied_arm_bodies_are_still_indexed(self):
        mask = " | ".join(f"Flags::BIT{i}" for i in range(24))
        work = " ".join(f"state.update({i});" for i in range(16))
        for source in [f"fn mask() {{ let flags = {mask}; use_flags(flags); }}",
                       f"fn apply() {{ match x {{ A | B | C => {{ {work} }}, _ => () }} }}"]:
            with self.subTest(source=source):
                other = source.replace("A | B | C", "D | E | F").replace("state", "ctx")
                self.assertTrue(list(new_matches([("b.rs", other)], [], [("a.rs", source)])))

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
                self.assertEqual(list(new_matches(
                    [("a/kit.rs", source), ("b/kit.rs", source)], [], [])), [])

    def test_rust_advisory_skips_forwarded_argument_conversions(self):
        for body in [
            "self.write_u64(u64::from(value));",
            "self.write_u64(value.into(),)",
            "self.write_u64(value as u64);",
        ]:
            with self.subTest(body=body):
                methods = "\n".join(
                    f"fn write_{ty}(&mut self, value: {ty}) {{ {body} }}"
                    for ty in ("u8", "u16", "u32")
                )
                source = f"impl Hasher for Example {{\n{methods}\n}}"
                self.assertEqual(list(new_matches([("hash.rs", source)], [], [])), [])

    def test_rust_conversions_do_not_hide_copied_logic(self):
        for body in [
            "self.write(u64::from(parse(value)));",
            "self.write(u64::from(value) + 1);",
            "self.write(value.into()); self.commit();",
            "self.prepare(); self.write(u64::from(value));",
            "self.total = u64::from(value);",
            "if value != 0 { self.write(value as u64); }",
        ]:
            with self.subTest(body=body):
                source = f"fn apply(&mut self, value: u8) {{ {body} }}"
                copy = source.replace("value", "input")
                self.assertEqual(list(new_matches([("b.rs", copy)], [], [("a.rs", source)])),
                                 [(("b.rs", 1, 1), ("a.rs", 1, 1), "same structure after renaming")])

    def test_rust_advisory_keeps_state_changes_and_composed_calls(self):
        for body in [
            "if super::secondary::validate_input(ctx)? { ctx.ready = true; } Ok(())",
            "super::prepare(ctx)?; super::commit(ctx)",
        ]:
            with self.subTest(body=body):
                source = f"fn apply(ctx: &mut Context) -> Result<(), String> {{ {body} }}"
                self.assertEqual(list(new_matches([("b.rs", source)], [], [("a.rs", source)])),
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
                self.assertEqual(list(new_matches(changed, [], owner)), [])
        self.assertEqual(list(new_matches([("b/secondary.rs", renamed)], [], owner)),
                         [(("b/secondary.rs", 1, 5), ("a/secondary.rs", 1, 5), "same structure after renaming")])

    def test_rust_advisory_keeps_literal_match_selectors(self):
        for selector, other in [('"melee"', '"burst"'), ("1", "2"), ('Err("a")', 'Err("b")')]:
            with self.subTest(selector=selector):
                source = f'fn apply(input: Input) {{ match input {{ {selector} => commit(input), _ => cancel() }} }}'
                owner = [("a.rs", source)]
                renamed = source.replace("input", "action")
                changed = renamed.replace(selector, other)
                self.assertEqual(list(new_matches([("b.rs", changed)], [], owner)), [])
                self.assertEqual(list(new_matches([("b.rs", renamed)], [], owner)),
                                 [(("b.rs", 1, 1), ("a.rs", 1, 1), "same structure after renaming")])

    def test_rust_validation_survives_reworded_nested_diagnostics(self):
        for error in ('failure("Duplicate field", loc)', 'format!("Duplicate field {}", key)'):
            source = f"fn check(key: Key) {{ if seen.insert(key).is_some() {{ return Err({error}); }} }}"
            renamed = source.replace("seen", "visited").replace("Duplicate field", "Repeated input")
            with self.subTest(error=error):
                self.assertEqual(list(new_matches([("b.rs", renamed)], [], [("a.rs", source)])),
                                 [(("b.rs", 1, 1), ("a.rs", 1, 1), "same structure after renaming")])

    def test_rust_fixture_values_distinguish_cases_without_hiding_a_real_copy(self):
        source = '''fn first_cast() {
    let pair = Cast { character: "mint", weapon: "fork_a", delay: 10 }.run();
    assert_eq!(pair.report["hits"], 2);
    pair.assert_damage(4, 25);
}'''
        renamed = source.replace("first_cast", "second_cast").replace("pair", "run_pair")
        for value, other in [('"mint"', '"zero"'), ('"hits"', '"ticks"'), ("10", "20"), ("25", "50")]:
            with self.subTest(value=value):
                different = source.replace(value, other)
                self.assertEqual(list(new_matches([("b.rs", renamed)], [], [("a.rs", different)])), [])
                # The first similar case must not take ownership of a different fixture's copy.
                owners = [("a.rs", different), ("original.rs", source)]
                self.assertEqual(list(new_matches([("b.rs", renamed)], [], owners)),
                                 [(("b.rs", 1, 5), ("original.rs", 1, 5), "same structure after renaming")])

    def test_rust_literal_tables_and_embedded_files_are_distinct(self):
        def table(value):
            rows = ", ".join([f"({value}, {value}, {value})"] * 12)
            return f"fn cases() {{ for (a, b, c) in [{rows}] {{ check(a, b, c); }} }}"

        loader = 'fn load() -> Input { json::parse(include_bytes!(concat!(env!("ROOT"), "/a.json"))).unwrap() }'
        for source, other in [(table("1"), table('"one"')), (table("1"), table("2")),
                              (loader, loader.replace("a.json", "b.json"))]:
            with self.subTest(source=source):
                self.assertEqual(list(new_matches([("b.rs", other)], [], [("a.rs", source)])), [])
                self.assertTrue(list(new_matches([("b.rs", source)], [], [("a.rs", source)])))

    def test_rust_long_parameters_do_not_crowd_the_body_out_of_the_match(self):
        params = ", ".join(f"arg{i}: Option<&str>" for i in range(7))
        source = f"fn apply({params}) {{ let mut state = arg0.prepare().unwrap(); state.commit(arg1); }}"
        owner = [("a.rs", source)]
        renamed = source.replace("arg", "value").replace("state", "result")
        self.assertEqual(list(new_matches([("b.rs", renamed.replace("commit", "cancel"))], [], owner)), [])
        self.assertEqual(list(new_matches([("b.rs", renamed)], [], owner)),
                         [(("b.rs", 1, 1), ("a.rs", 1, 1), "same structure after renaming")])

    def test_numeric_separators_and_literal_types(self):
        examples = [
            ("rs", "fn sum(value: u64) -> u64 { value.checked_add(1000).unwrap() }"),
            ("ts", "function sum(value: number) { return Math.floor(value) + 1000; }"),
            ("py", "def total(value):\n    whole = int(value)\n    return max(whole, 1000)\n"),
        ]
        for suffix, source in examples:
            with self.subTest(suffix=suffix):
                owner = [("a." + suffix, source)]
                formatted = [("b." + suffix, source.replace("1000", "1_000"))]
                different = [("b." + suffix, source.replace("1000", '"1000"'))]
                self.assertTrue(list(new_matches(formatted, [], owner)))
                self.assertEqual(list(new_matches(different, [], owner)), [])

    def test_js_advisory_compares_bodies_after_destructured_parameters(self):
        for signature in (
            "({ a, b, c, d, e, f, })",
            "({ a, b, c, d, e, f, }: { [key: string]: number }): { result: number }",
            "({ a, b, c, d, e, f, } = defaults({ a: 1 }))",
            "(a: number, b: number, " + ", ".join(f"arg{i}: number" for i in range(13)) + ")",
        ):
            with self.subTest(signature=signature):
                header = "function total" + signature + " {\n"
                source = header + "  return { result: a + b };\n}"
                owner = [("owner.tsx", source)]
                other = source.replace("total", "difference").replace("+", "-")
                self.assertEqual(list(new_matches([("other.ts", other)], [], owner)), [])
                copy = source.replace("total", "sum")
                self.assertEqual(list(new_matches([("copy.ts", copy)], [], owner)),
                                 [(("copy.ts", 1, 3), ("owner.tsx", 1, 3), "same structure after renaming")])

    def test_js_tables_keep_keys_and_data_but_allow_a_renamed_binding(self):
        for key, value, other_value in [("key{}", "'label{}'", "'value{}'"),
                                         ('"key{}"', "{}", "9{}"), ("key{}", "-{}", "-9{}"),
                                         ("key{}", "true", "false")]:
            with self.subTest(key=key, value=value):
                def table(binding, data):
                    rows = ", ".join(f"{key.format(i)}: {data.format(i)}" for i in range(25))
                    return f"const {binding} = {{ {rows} }};"

                owner = [("a.js", table("lookup", value))]
                copy = table("mapping", value)
                for other in (copy.replace("key", "field"), table("mapping", other_value)):
                    self.assertEqual(list(new_matches([("b.ts", other)], [], owner)), [])
                self.assertTrue(list(new_matches([("b.ts", copy)], [], owner)))

    def test_js_local_renames_keep_typed_parameters_callbacks_and_comparisons(self):
        source = """function convert(row: { amount: number }, apply: (n: number) => number) {
    const raw = row.amount;
    const capped = raw < limit ? raw : 100;
    return { result: apply(capped) };
}"""
        copy = source.replace("row", "input").replace("apply", "scale").replace("raw", "amount")
        owner = [("a.ts", source)]
        self.assertEqual(list(new_matches([("b.ts", copy)], [], owner)),
                         [(("b.ts", 1, 5), ("a.ts", 1, 5), "same structure after renaming")])
        other = copy.replace("result:", "discount:")
        self.assertEqual(list(new_matches([("b.ts", other)], [], owner)), [])

    def test_js_different_fields_are_not_local_renames(self):
        for selector in (".field{}", "?.field{}", "['field{}']"):
            with self.subTest(selector=selector):
                fields = [selector.format(i) for i in range(8)]
                source = "".join(f"if (row{field} !== undefined) out.push(row{field});\n"
                                 for field in fields)
                owner = [("a.mjs", source)]
                self.assertEqual(list(new_matches(owner, [], [])), [])
                copy = source.replace("row", "item").replace("out", "items")
                other = copy.replace("field", "other")
                self.assertEqual(list(new_matches([("b.ts", other)], [], owner)), [])
                self.assertTrue(list(new_matches([("b.ts", copy)], [], owner)))

    def test_js_wrappers_keep_their_component_and_operation(self):
        for expr, target in [("render(<Panel item={row} />)", "Panel"),
                             ("<Panel>{row}</Panel>", "Panel"),
                             ("encode(row)", "encode"), ("codec.encode(row)", "encode")]:
            with self.subTest(expr=expr):
                source = "function draw(row: Item): Result { return " + expr + "; }"
                owner = [("a.tsx", source)]
                copy = source.replace("draw", "paint").replace("row", "record")
                other = copy.replace(target, "Other")
                self.assertEqual(list(new_matches([("b.tsx", other)], [], owner)), [])
                self.assertTrue(list(new_matches([("b.tsx", copy)], [], owner)))

    def test_overlapping_windows_need_distinct_token_occurrences(self):
        # Twelve statements fit one full window and part of another.
        statement = "sink.push(read(x));"
        for separator in (" ", "\n"):
            with self.subTest(separator=separator):
                source = (statement + separator) * 12
                owner = [("a.js", source)]
                self.assertEqual(list(new_matches(owner, [], [])), [])
                self.assertTrue(list(new_matches([("a.js", source * 2)], owner, [])))
                self.assertTrue(list(new_matches([("b.js", source)], [], owner)))

    def test_css_advisory_skips_import_lists_but_indexes_following_rules(self):
        imports = "".join(f'@import "./style-{i}.css";\n' for i in range(24))
        self.assertEqual(list(new_matches([("index.css", imports)], [], [])), [])
        rules = ".panel { " + " ".join(f"--size-{i}: {i}px;" for i in range(15)) + " }"
        matches = new_matches([("index.css", imports + rules)], [], [("owner.css", rules)])
        self.assertIn((("index.css", 25, 25), ("owner.css", 1, 1), "identical tokens"), list(matches))

    def test_new_copy_in_changed_owner_reports_only_added_span(self):
        helper = "fn sum(a: u64, b: u64) -> u64 { a.checked_add(b).unwrap() }\n"
        previous = [("a.rs", helper)]
        changed = [("a.rs", helper + helper.replace("sum", "second"))]
        self.assertEqual(list(new_matches(changed, previous, [("b.rs", helper)])),
                         [(("a.rs", 2, 2), ("a.rs", 1, 1), "same structure after renaming")])

    def test_advisory_distinguishes_a_third_copy_from_a_move(self):
        definition = "fn sum(a: u64, b: u64) -> u64 { a.checked_add(b).unwrap() }"
        owners = [("a.rs", definition), ("b.rs", definition)]
        copy = [("third.rs", definition)]
        self.assertEqual(list(new_matches(copy, [], owners)),
                         [(("third.rs", 1, 1), ("a.rs", 1, 1), "identical tokens")])
        self.assertEqual(list(new_matches(copy, owners[:1], owners[1:])), [])
        self.assertEqual(list(new_matches(owners, owners, [])), [])


if __name__ == "__main__":
    unittest.main()
