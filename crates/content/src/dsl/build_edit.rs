//! Apply card edits to parsed DSL declarations without evaluating a rotation.
use super::{
    DeclarationKind, Field, Lexer, Token, TokenKind,
    catalog::Catalog,
    configuration::failure,
    inspection::{self, ActorInspection, PartyInspection, SetInspection, WeaponInspection},
    validation::Diagnostic,
};
use crate::build::studio_projection::{stat_key, stat_label};
use ntesim_core::formula::Ratio;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, ops::Range};

#[derive(Debug, Serialize)]
pub struct WeaponChoices {
    pub ranks: BTreeMap<String, &'static str>,
}

/// Offer the character's weapon group independently of rotation inputs.
pub fn weapon_choices(source: &str, slot: usize) -> Result<WeaponChoices, Vec<Diagnostic>> {
    use ntesim_data::weapon_definitions::{Rarity, definitions};
    let (script, config) = inspection::prepare(source)?;
    let actor = config.actors.get(slot).ok_or_else(|| {
        vec![failure(
            "Unknown party slot.".into(),
            &script.declarations[0].loc,
        )]
    })?;
    let group = ntesim_data::character::definition(&actor.actor.character_id)
        .map_err(|message| vec![failure(message, &actor.loc)])?
        .weapon_group;
    let ranks = definitions()
        .iter()
        .filter(|item| item.group == group)
        .map(|item| {
            let id = format!("weapon:{}", item.native_id.to_ascii_lowercase());
            let rank = match item.rarity {
                Rarity::Orange => "S",
                Rarity::Purple => "A",
                Rarity::Blue => "B",
            };
            (id, rank)
        })
        .collect();
    Ok(WeaponChoices { ranks })
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Build {
    slot: usize,
    level: u32,
    max_level: u32,
    awakening: ntesim_data::AwakeningSelection,
    talent_levels: [u32; 3],
    purchased_qte_level: u32,
    gender: Option<crate::simulation::ZeroGender>,
    weapon: Option<WeaponInspection>,
    set: Option<SetInspection>,
    additive_stats: BTreeMap<String, Ratio>,
}

impl Build {
    fn purchases(&self) -> [u32; 4] {
        let [normal, skill, ultimate] = self.talent_levels;
        [normal, skill, ultimate, self.purchased_qte_level]
    }
}

impl From<&ActorInspection> for Build {
    fn from(a: &ActorInspection) -> Self {
        Self {
            slot: a.slot,
            level: a.level,
            max_level: a.max_level.unwrap_or(a.level),
            awakening: a.awakening.clone(),
            talent_levels: a.talent_levels,
            purchased_qte_level: a.purchased_qte_level,
            gender: a.gender,
            weapon: a.weapon.clone(),
            set: a.set.clone(),
            additive_stats: a.additive_stats.clone(),
        }
    }
}

// Use a decimal when it terminates. Repeating fractions stay exact DSL expressions.
fn stat_literal(value: Ratio) -> String {
    let n = u128::from(value.numerator);
    let d = u128::from(value.denominator);
    let mut rest = n % d;
    let mut text = (n / d).to_string();
    if rest != 0 {
        let mut factors = d;
        for prime in [2, 5] {
            while factors.is_multiple_of(prime) {
                factors /= prime;
            }
        }
        if factors != 1 {
            return format!("{n}/{d}");
        }
        text.push('.');
        while rest != 0 {
            rest *= 10;
            text.push(char::from(b'0' + (rest / d) as u8));
            rest %= d;
        }
    }
    text
}

struct Changes<'a> {
    source: &'a str,
    edits: Vec<(usize, usize, String)>,
}

// Leave comments in the source, including those between tokens of a moved expression.
fn token_ranges<'a>(source: &'a str, tokens: &'a [Token]) -> impl Iterator<Item = Range<usize>> {
    tokens
        .chunk_by(|a, b| {
            source[a.loc.offset + a.loc.length..b.loc.offset]
                .trim()
                .is_empty()
        })
        .map(|part| {
            let last = &part.last().unwrap().loc;
            part[0].loc.offset..last.offset + last.length
        })
}

fn expression_text(source: &str, tokens: &[Token]) -> String {
    token_ranges(source, tokens)
        .map(|r| &source[r])
        .collect::<Vec<_>>()
        .join(" ")
}

// A standalone '=' always starts a field value. '==' in an expression is a separate token.
fn stat_values<'a>(
    line: &'a [Token],
    pairs: &'a [Field],
) -> impl Iterator<Item = (&'static str, &'a [Token])> {
    let values = line[..line.len() - 1]
        .split(|t| t.kind == TokenKind::Eq)
        .skip(1);
    pairs
        .iter()
        .zip(values)
        .enumerate()
        .map(move |(i, (field, part))| {
            // Exclude the next label (an identifier and optional percent sign).
            let tail = pairs
                .get(i + 1)
                .map_or(0, |next| 1 + usize::from(next.key.ends_with('%')));
            (
                stat_key(&field.key).expect("validated stat"),
                &part[..part.len() - tail],
            )
        })
}

impl Changes<'_> {
    fn talents(
        &mut self,
        character: &[Token],
        expressions: &[&[Token]],
        old: [u32; 4],
        new: [u32; 4],
    ) {
        let value = if new == [new[0]; 4] {
            // Restore a shared formula when the untouched purchases agree on one.
            let mut retained = expressions
                .iter()
                .enumerate()
                .filter(|(i, _)| old[*i] == new[*i])
                .map(|(_, tokens)| expression_text(self.source, tokens));
            retained
                .next()
                .filter(|first| retained.all(|text| text == *first))
                .unwrap_or_else(|| new[0].to_string())
        } else if let [shared] = expressions {
            let original = expression_text(self.source, shared);
            [0, 1, 2, 3]
                .map(|i| {
                    if new[i] == old[i] {
                        original.clone()
                    } else {
                        new[i].to_string()
                    }
                })
                .join(",")
        } else {
            for (i, tokens) in expressions.iter().enumerate() {
                if new[i] != old[i] {
                    self.replace(tokens, new[i].to_string());
                }
            }
            return;
        };
        self.field(character, "talent", Some(value));
    }

    fn replace(&mut self, tokens: &[Token], mut value: String) {
        for range in token_ranges(self.source, tokens) {
            self.edits
                .push((range.start, range.end, std::mem::take(&mut value)));
        }
    }

    fn field(&mut self, tokens: &[Token], key: &str, value: Option<String>) {
        // Gender can also appear inside +params. Keep its surrounding list intact.
        let mut depth = 0;
        let mut start = None;
        for i in 2..tokens.len() {
            let kind = &tokens[i].kind;
            // A percentage key such as start_hp% also ends the preceding value.
            let percent = tokens
                .get(i + 1)
                .is_some_and(|t| t.kind == TokenKind::Percent);
            let assignment = (depth == 0 || key == "gender")
                && matches!(kind, TokenKind::Ident(_))
                && tokens
                    .get(i + 1 + usize::from(percent))
                    .is_some_and(|t| t.kind == TokenKind::Eq);
            let params = *kind == TokenKind::Plus
                && tokens
                    .get(i + 1)
                    .is_some_and(|t| matches!(&t.kind, TokenKind::Ident(k) if k == "params"))
                && tokens.get(i + 2).is_some_and(|t| t.kind == TokenKind::Eq);
            let param_end = depth == 1
                && matches!(kind, TokenKind::Comma | TokenKind::RBracket)
                && key == "gender";
            if assignment || params || param_end || *kind == TokenKind::Semicolon {
                if let Some(first) = start {
                    if let Some(text) = value {
                        self.replace(&tokens[first + 2..i], text);
                    } else {
                        self.replace(&tokens[first..i], String::new());
                    }
                    return;
                }
                if assignment && matches!(kind, TokenKind::Ident(k) if k == key) {
                    start = Some(i);
                }
            }
            match kind {
                TokenKind::LBracket => depth += 1,
                TokenKind::RBracket => depth -= 1,
                _ => {}
            }
        }
        if let Some(text) = value {
            let end = tokens.last().unwrap().loc.offset;
            self.edits.push((end, end, format!(" {key}={text}")));
        }
    }

    fn apply(mut self) -> String {
        let mut output = self.source.to_owned();
        self.edits.sort_by_key(|edit| edit.0);
        for (start, end, value) in self.edits.into_iter().rev() {
            output.replace_range(start..end, &value);
        }
        output
    }
}

pub fn edit(source: &str, build: &Build) -> Result<String, Vec<Diagnostic>> {
    let (script, config) = inspection::prepare(source)?;
    let invalid = |message| vec![failure(message, &script.declarations[0].loc)];
    let actor = config
        .actors
        .get(build.slot)
        .ok_or_else(|| invalid("Unknown party slot.".into()))?;
    let fail = |message| vec![failure(message, &actor.loc)];
    let before = Build::from(&PartyInspection::from_configuration(&config).actors[build.slot]);
    let build = &Build {
        gender: build.gender.or(before.gender),
        ..build.clone()
    };
    let rewrite_stats = before.additive_stats != build.additive_stats
        || (build.additive_stats.is_empty() && script.declarations.iter().any(|d| {
            matches!(&d.kind, DeclarationKind::Stats { actor: owner, .. } if owner == &actor.name)
        }));
    if before == *build && !rewrite_stats {
        return Ok(source.to_owned());
    }
    let catalog = Catalog::new(ntesim_data::stat_projection::frozen_tables()).map_err(fail)?;
    let name = |id: &str| {
        catalog
            .equipment_name(id)
            .ok_or_else(|| fail(format!("Unknown equipment '{id}'.")))
    };
    let mut tokens = Lexer::new(source)
        .tokenize_all()
        .map_err(|error| fail(error.message))?;
    // Resolve the lexer’s UTF-16 boundaries once, before preparing byte edits.
    let mut utf16 = 0;
    let mut byte = 0;
    let mut advance = |target| {
        while utf16 < target {
            let ch = source[byte..].chars().next().expect("lexer boundary");
            utf16 += ch.len_utf16();
            byte += ch.len_utf8();
        }
        byte
    };
    let boundaries: Vec<_> = tokens.iter().map(|t| t.loc.offset).collect();
    for token in &mut tokens {
        let end = token.loc.offset + token.loc.length;
        token.loc.offset = advance(token.loc.offset);
        token.loc.length = advance(end) - token.loc.offset;
    }
    let declaration = |offset| {
        let from = boundaries.partition_point(|&at| at < offset);
        let len = tokens[from..]
            .iter()
            .position(|t| t.kind == TokenKind::Semicolon)
            .unwrap();
        &tokens[from..=from + len]
    };
    let mut changes = Changes {
        source,
        edits: vec![],
    };
    let character = declaration(actor.loc.offset);
    if (before.level, before.max_level) != (build.level, build.max_level) {
        changes.field(
            character,
            "lvl",
            Some(format!("{}/{}", build.level, build.max_level)),
        );
    }
    if let Some(gender) = build.gender.filter(|_| before.gender != build.gender) {
        use crate::simulation::ZeroGender;
        let name = match gender {
            ZeroGender::Male => "male",
            ZeroGender::Female => "female",
        };
        changes.field(character, "gender", Some(name.into()));
    }
    if before.awakening != build.awakening {
        changes.field(
            character,
            "awakening",
            Some(serde_json::json!(build.awakening).to_string()),
        );
    }
    let mut weapon = None;
    let mut cartridge = None;
    let mut stats = Vec::new();
    let mut expressions = BTreeMap::<&str, Vec<String>>::new();
    let mut stats_anchor = 0;
    for d in &script.declarations {
        match &d.kind {
            DeclarationKind::Character {
                actor: owner,
                talents: Some(talents),
                ..
            } if owner == &actor.name && before.purchases() != build.purchases() => {
                let values: Vec<_> = talents
                    .expressions()
                    .iter()
                    .map(|expr| {
                        let start = expr.range.offset;
                        let end = start + expr.range.length;
                        &tokens[boundaries.partition_point(|&at| at < start)
                            ..boundaries.partition_point(|&at| at < end)]
                    })
                    .collect();
                changes.talents(character, &values, before.purchases(), build.purchases());
            }
            DeclarationKind::Weapon { actor: owner, .. } if owner == &actor.name => {
                weapon = Some(declaration(d.loc.offset))
            }
            DeclarationKind::Stats {
                actor: owner,
                pairs,
            } if owner == &actor.name => {
                let line = declaration(d.loc.offset);
                if rewrite_stats {
                    for (key, value) in stat_values(line, pairs) {
                        if build.additive_stats.get(key) != before.additive_stats.get(key) {
                            continue;
                        }
                        if value.iter().any(|t| matches!(t.kind, TokenKind::Ident(_))) {
                            // A referenced constant may be declared between stat rows.
                            stats_anchor = stats.len();
                        }
                        let text = expression_text(source, value);
                        expressions.entry(key).or_default().push(text);
                    }
                }
                stats.push(line);
            }
            DeclarationKind::Cartridge { actor: owner, .. } if owner == &actor.name => {
                cartridge = Some(declaration(d.loc.offset))
            }
            _ => {}
        }
    }
    let mut additions = vec![];
    match (&build.weapon, weapon) {
        (None, Some(line)) => changes.replace(line, String::new()),
        (Some(w), None) => {
            let fons = w.fons.map(|v| format!(" fons={v}")).unwrap_or_default();
            additions.push(format!(
                "weapon={} refine={} lvl={}/{}{fons}",
                name(&w.id)?,
                w.refinement,
                w.level,
                w.max_level
            ));
        }
        (Some(w), Some(line)) => {
            let old = before.weapon.as_ref().unwrap();
            if w.id != old.id {
                changes.field(line, "weapon", Some(name(&w.id)?.into()));
            }
            if w.refinement != old.refinement {
                changes.field(line, "refine", Some(w.refinement.to_string()));
            }
            if (w.level, w.max_level) != (old.level, old.max_level) {
                changes.field(line, "lvl", Some(format!("{}/{}", w.level, w.max_level)));
            }
            if w.fons != old.fons {
                changes.field(line, "fons", w.fons.map(|v| v.to_string()));
            }
        }
        _ => {}
    }
    match (&build.set, cartridge) {
        (None, Some(line)) => changes.replace(line, String::new()),
        (Some(s), None) => additions.push(format!("cartridge={} count={}", name(&s.id)?, s.count)),
        (Some(s), Some(line)) if build.set != before.set => {
            changes.field(line, "cartridge", Some(name(&s.id)?.into()));
            changes.field(line, "count", Some(s.count.to_string()));
        }
        _ => {}
    }
    let mut anchor = character;
    if rewrite_stats {
        let mut fields = Vec::new();
        for (key, &value) in &build.additive_stats {
            let label = stat_label(key);
            if stat_key(label) != Some(key.as_str()) {
                return Err(fail(format!("Unknown additive stat '{key}'.")));
            }
            let expression = match expressions.get(key.as_str()).map(Vec::as_slice) {
                None => stat_literal(value),
                Some([term]) => term.clone(),
                Some(terms) => format!("({})", terms.join(")+(")),
            };
            fields.push(format!("{label}={expression}"));
        }
        if stats_anchor != 0 {
            stats.swap(0, stats_anchor);
        }
        let mut lines = stats.into_iter();
        if !fields.is_empty() {
            let text = format!("stats {}", fields.join(" "));
            if let Some(first) = lines.next() {
                changes.replace(first, format!("{} add {text};", actor.name));
            } else {
                if additions.is_empty() {
                    anchor = cartridge.or(weapon).unwrap_or(character);
                }
                additions.push(text);
            }
        }
        for line in lines {
            changes.replace(line, String::new());
        }
    }
    let end = anchor.last().unwrap().loc.offset + 1;
    // Keep an end-of-line note attached to the original declaration.
    let tail = source[end..].lines().next().unwrap_or_default();
    let end = if tail.trim_start().starts_with('#') || tail.trim_start().starts_with("//") {
        end + tail.len()
    } else {
        end
    };
    let newline = if source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    for gear in additions {
        changes
            .edits
            .push((end, end, format!("{newline}{} add {gear};", actor.name)));
    }
    let edited = changes.apply();
    let (_, after) = inspection::prepare(&edited)?;
    if Build::from(&PartyInspection::from_configuration(&after).actors[build.slot]) != *build {
        return Err(fail("Could not verify the edited build.".into()));
    }
    Ok(edited)
}
