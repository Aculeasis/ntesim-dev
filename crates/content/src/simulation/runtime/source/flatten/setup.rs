//! Concrete configuration without round-tripping projected stats through JSON.
use crate::dsl::{
    AwakeningSelection, DeclarationKind, Expression, ExpressionKind, Script, ScriptItem,
    SetDestination, StatementKind,
    evaluate::{Bindings, Evaluator, Value},
};
use std::fmt::Write;

fn value(value: &Value) -> Result<String, String> {
    Ok(match value {
        Value::Number(number) => number.script_literal(),
        Value::Boolean(flag) => flag.to_string(),
        Value::Text(text) => serde_json::to_string(text).map_err(|e| e.to_string())?,
        Value::Range(min, max) => format!("{},{}", self::value(min)?, self::value(max)?),
    })
}

fn expression(expr: &Expression, constants: &Bindings) -> Result<String, String> {
    // Identifiers in typed configuration fields also denote named policies,
    // techniques, actor selections and targets, rather than numeric bindings.
    if let ExpressionKind::Identifier(name) = &expr.kind
        && !constants.0.contains_key(name)
    {
        return Ok(name.clone());
    }
    let evaluated = Evaluator::default()
        .evaluate(expr, constants)
        .map_err(|e| e.message)?;
    value(&evaluated)
}

fn pairs(pairs: &[crate::dsl::Field], constants: &Bindings) -> Result<String, String> {
    pairs
        .iter()
        .map(|field| {
            let (key, expr) = (&field.key, &field.value);
            let empty = Bindings::default();
            let bindings = if matches!(&expr.kind, ExpressionKind::Identifier(_))
                && matches!(
                    key.as_str(),
                    "technique" | "gender" | "actor" | "source" | "basis" | "target"
                ) {
                &empty
            } else {
                constants
            };
            Ok(format!("{key}={}", expression(expr, bindings)?))
        })
        .collect::<Result<Vec<_>, String>>()
        .map(|parts| parts.join(" "))
}

pub(super) fn render(
    script: &Script,
    constants: &Bindings,
    rotation_start: Option<usize>,
    seed: u64,
) -> Result<String, String> {
    let mut text = format!("options seed={seed} iteration=1");
    for option in &script.options {
        if !matches!(option.key.as_str(), "seed" | "iteration" | "workers") {
            write!(
                text,
                " {}={}",
                option.key,
                expression(&option.value, &Bindings::default())?
            )
            .unwrap();
        }
    }
    text.push_str(";\n\n");
    for item in script.items() {
        if rotation_start.is_some_and(|offset| item.loc().offset >= offset) {
            break;
        }
        let ScriptItem::Declaration(declaration) = item else {
            if let ScriptItem::Statement(statement) = item
                && let StatementKind::Set {
                    destination: SetDestination::LacrimosaTechnique,
                    value,
                } = &statement.kind
            {
                writeln!(
                    text,
                    "set lacrimosa.params.technique = {};",
                    expression(value, &Bindings::default())?
                )
                .unwrap();
            }
            continue;
        };
        let line = match &declaration.kind {
            DeclarationKind::Character {
                actor,
                level,
                awakening,
                talents,
                extra_fields,
                ..
            } => {
                let level = level.as_ref().ok_or("Missing character level.")?;
                let awakening = match awakening.as_ref().ok_or("Missing awakening.")? {
                    AwakeningSelection::Rank(rank) => rank.to_string(),
                    AwakeningSelection::Explicit(nodes) => format!(
                        "[{}]",
                        nodes
                            .iter()
                            .map(u32::to_string)
                            .collect::<Vec<_>>()
                            .join(",")
                    ),
                };
                let talents = talents.as_ref().ok_or("Missing talents.")?;
                format!(
                    "{actor} char lvl={}/{} awakening={awakening} talent={} {}",
                    level.current,
                    level.cap,
                    talents
                        .expressions()
                        .iter()
                        .map(|level| expression(level, constants))
                        .collect::<Result<Vec<_>, _>>()?
                        .join(","),
                    pairs(extra_fields, constants)?,
                )
            }
            DeclarationKind::Weapon {
                actor,
                weapon_id,
                refinement,
                level,
                extra_fields,
                ..
            } => {
                let level = level
                    .as_ref()
                    .map(|level| format!(" lvl={}/{}", level.current, level.cap))
                    .unwrap_or_default();
                format!(
                    "{actor} add weapon={weapon_id} refine={}{} {}",
                    refinement.ok_or("Missing refinement.")?,
                    level,
                    pairs(extra_fields, constants)?
                )
            }
            DeclarationKind::Cartridge {
                actor,
                cartridge_id,
                count,
                ..
            } => format!("{actor} add cartridge={cartridge_id} count={count}"),
            DeclarationKind::Stats {
                actor,
                pairs: fields,
                ..
            } => format!("{actor} add stats {}", pairs(fields, constants)?),
            DeclarationKind::PartyStats { pairs: fields } => {
                format!("party add stats {}", pairs(fields, constants)?)
            }
            DeclarationKind::Target { pairs: fields } => {
                format!("target {}", pairs(fields, constants)?)
            }
            DeclarationKind::Active { actor, .. } => format!("active {actor}"),
            DeclarationKind::Hurt { pairs: fields } => {
                format!("hurt every {}", pairs(fields, constants)?)
            }
            DeclarationKind::Incoming {
                actor,
                pairs: fields,
                ..
            } => format!("incoming {actor} {}", pairs(fields, constants)?),
            DeclarationKind::Dummy {
                kind,
                target,
                pairs: fields,
                ..
            } => format!(
                "dummy {} {kind} {}",
                target.as_deref().unwrap_or(""),
                pairs(fields, constants)?
            ),
            DeclarationKind::Interrupt {
                actor,
                pairs: fields,
                ..
            } => format!("interrupt {actor} {}", pairs(fields, constants)?),
            DeclarationKind::Combat {
                actor,
                pairs: fields,
                ..
            } => format!("combat {actor} {}", pairs(fields, constants)?),
        };
        writeln!(text, "{};", line.trim_end()).unwrap();
    }
    text.push('\n');
    Ok(text)
}
