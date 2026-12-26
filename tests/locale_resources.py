"""Opt-in checks for localization of client names and replay resources."""
from pathlib import Path
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
from locale_resources import inventory
from locale_terms import terms


class ClientTerms(unittest.TestCase):
    def test_form_titles_take_precedence_over_shared_catalog_name(self):
        catalog = {"characters": {}, "weapons": {}, "sets": {},
                   "abilities": {"normal": "Skill", "evolved": "Skill", "alias": "Unique"}}
        source = {"Hero_SkillDes": {"normal_name": "Skill", "evolved_name": "Form skill",
                                    "client_name": "Unique"}}
        target = {"Hero_SkillDes": {"normal_name": "A", "evolved_name": "B", "client_name": "C"}}
        with patch("locale_terms.load", return_value=catalog):
            self.assertEqual(dict(terms(source, target))["abilities"],
                             {"normal": "A", "evolved": "B", "alias": "C"})
            del target["Hero_SkillDes"]["evolved_name"]
            with patch("sys.stderr"):
                self.assertNotIn("evolved", dict(terms(source, target))["abilities"])


class ReplayResources(unittest.TestCase):
    def setUp(self):
        self.queries = Path("queries.rs")
        self.owner = Path("hero/skill.rs")
        self.sources = {
            self.queries: '''
                impl RuntimeState {
                    fn inspection_counters(&self) -> &'static [&'static str] {
                        match self {
                            Self::Hero(_) => &["first", "second",],
                            _ => &[],
                        }
                    }
                }
            ''',
            self.owner: '''
                impl crate::characters::OwnerState for State {
                    fn resources(&self) -> ResourceSummaries {
                        BTreeMap::from([
                            ("hero.meter".into(), Pool::new(0, 1).expect("hero.error")),
                            ("hero.charges".into(), self.charges.clone()),
                        ])
                    }
                    fn fractional_resources(&self) -> Result<FractionalSummaries, String> {
                        super::ledger::summary(self).map(exact_summaries)
                    }
                }
                // fn resources() { pools.insert("ignored.comment".into(), pool); }
                #[cfg(test)] mod tests {
                    fn resources() { pools.insert("ignored.test".into(), pool); }
                }
            ''',
            Path("hero/ledger.rs"): '''
                fn summary(state: &State) -> Result<Pools, String> {
                    pools.insert("hero.meter".into(), state.exact());
                    if state.active { pools.insert("hero.loan".into(), state.loan()); }
                    Ok(pools)
                }
                fn other() { buffs.insert("ignored.effect".into(), buff); }
            ''',
        }

    def test_only_emitted_resources(self):
        found = inventory(self.sources)
        self.assertEqual(set(found), {"first", "second", "hero.meter", "hero.charges", "hero.loan"})
        self.assertIn("ledger.rs", found["hero.loan"])

    def test_in_place_and_exact_resources(self):
        self.sources[self.owner] = '''
            impl OwnerState for State {
                fn resources(&self, out: &mut ResourceSummaries) {
                    state::write_resources(out, [("hero.meter", self.meter), ("hero.keys", self.keys)]);
                }
                fn exact_resource(&self) -> Option<(&'static str, &ExactPool)> {
                    self.power.as_ref().map(|p| &p.pool).map(|p| ("hero.power", p))
                }
                fn fractional_resources(&self, out: &mut FractionalSummaries) {
                    super::ledger::write_summary(self, out)
                }
            }
            impl OwnerState for Other {
                fn exact_resource(&self) -> Option<(&'static str, &ExactPool)> {
                    Some(("other.energy", &self.energy))
                }
            }
        '''
        self.sources[Path("hero/ledger.rs")] = '''
            fn write_summary(state: &State, out: &mut FractionalSummaries) {
                for (id, value) in [("ignored", 0)] { cache.insert(id.into(), value); }
                for (name, pool) in [("hero.loan", state.loan()), ("hero.debt", state.debt())] {
                    out.insert(name.into(), pool.summary());
                }
                state::write_exact_resource(out, "hero.stock", state.stock.summary());
            }
        '''
        self.assertEqual(set(inventory(self.sources)), {
            "first", "second", "hero.meter", "hero.keys", "hero.power", "other.energy",
            "hero.loan", "hero.debt", "hero.stock",
        })
        for key in ["hero.meter", "hero.power", "other.energy"]:
            with self.subTest(key=key), self.assertRaisesRegex(ValueError, self.owner.name):
                source = self.sources[self.owner].replace(f'"{key}"', 'computed_id()')
                inventory({**self.sources, self.owner: source})

    def test_unrelated_maps_and_hooks(self):
        baseline = inventory(self.sources)
        self.sources[self.owner] += '''
            impl Other { fn resources(&self) { self.cache.insert("unrelated", 1); } }
            macro_rules! unused { () => {
                impl OwnerState for Dummy { fn resources(&self) { unreachable!() } }
            } }
        '''
        helper = Path("hero/ledger.rs")
        self.sources[helper] = self.sources[helper].replace('Ok(pools)', '''
            let mut other = BTreeMap::from([("hero.unrelated", 1)]);
            other.insert("not.an.id", 2);
            Ok(pools)
        ''')
        self.assertEqual(inventory(self.sources), baseline)

    def test_unsupported_patterns_require_review(self):
        for file, before, after in [
            (self.queries, '&["first", "second",]', 'SHARED_COUNTERS'),
            (self.owner, '"hero.charges"', 'computed_id()'),
            (self.owner, 'ledger::summary', 'other::summary'),
        ]:
            with self.subTest(after=after), self.assertRaisesRegex(ValueError, file.name):
                inventory({**self.sources, file: self.sources[file].replace(before, after)})


if __name__ == "__main__":
    unittest.main()
