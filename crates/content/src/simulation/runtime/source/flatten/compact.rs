//! Human-readable visits derived from the verified export plan.
use super::{ConcreteInput, FlattenedScript, Step, duration, parameters};
use std::{collections::BTreeSet, fmt::Write};

fn readable_time(us: u64) -> String {
    let (divisor, digits, unit) = match us {
        0..=999 => return duration(us),
        1000..=999_999 => (1000, 3, "ms"),
        _ => (1_000_000, 6, "s"),
    };
    let value = format!("{}.{:0digits$}", us / divisor, us % divisor);
    format!(
        "{}{unit}",
        value.trim_end_matches('0').trim_end_matches('.')
    )
}

fn switch(step: &Step) -> Option<&str> {
    match &step.input {
        ConcreteInput::Action { actor, button, .. } if button == "swap" => Some(actor),
        _ => None,
    }
}

// Bound the pattern search even for thousands of identical attacks.
pub(super) fn flush_buttons(buttons: &mut Vec<&str>, tokens: &mut Vec<String>) {
    let mut rest = buttons.as_slice();
    while !rest.is_empty() {
        let mut consumed = 1;
        for width in 1..=6.min(rest.len() / 2) {
            let pattern = &rest[..width];
            let count = rest
                .chunks_exact(width)
                .take_while(|part| *part == pattern)
                .count();
            if count > 1 {
                tokens.push(if width == 1 {
                    format!("{}{count}", pattern[0])
                } else {
                    format!("({})×{count}", pattern.join(" "))
                });
                consumed = width * count;
                break;
            }
        }
        if consumed == 1 {
            tokens.push(rest[0].to_owned());
        }
        rest = &rest[consumed..];
    }
    buttons.clear();
}

fn visit(steps: &[Step]) -> String {
    let mut tokens = Vec::new();
    let mut buttons = Vec::new();
    for step in steps {
        if step.observe_completion {
            flush_buttons(&mut buttons, &mut tokens);
            tokens.push(".time".to_owned());
        }
        if step.delay_us != 0 {
            flush_buttons(&mut buttons, &mut tokens);
            tokens.push(format!("delay({})", readable_time(step.delay_us)));
        }
        if let ConcreteInput::Action { button, params, .. } = &step.input {
            let key = match button.as_str() {
                "attack" => "N",
                "skill" => "E",
                "burst" => "Q",
                other => other,
            };
            if params.is_empty() && matches!(key, "N" | "E" | "Q") {
                buttons.push(key);
                continue;
            }
            if key == "swap"
                && params.is_empty()
                && steps.len() > 1
                && step.delay_us == 0
                && !step.observe_completion
            {
                continue;
            }
            flush_buttons(&mut buttons, &mut tokens);
            tokens.push(format!("{key}{}", parameters(params, readable_time)));
            continue;
        }
        flush_buttons(&mut buttons, &mut tokens);
        tokens.push(match &step.input {
            ConcreteInput::Text(text) => text.trim_end_matches(';').to_owned(),
            ConcreteInput::Wait(us) => format!("wait({})", readable_time(*us)),
            ConcreteInput::WaitUntil(us) => format!("wait_until({})", readable_time(*us)),
            ConcreteInput::Action { .. } => unreachable!(),
        });
    }
    flush_buttons(&mut buttons, &mut tokens);
    tokens.join(" ")
}

impl FlattenedScript {
    /// Summarize the verified presses, optionally starting rounds on entry to a named actor.
    pub fn compact(&self, round_start: Option<&str>) -> Result<String, String> {
        let mut seen = BTreeSet::new();
        let mut recurring = None;
        // Walk backwards so the earliest repeated site wins, even for nested passes.
        for step in self.steps.iter().rev() {
            if switch(step).is_some() && !seen.insert(step.loc.offset) {
                recurring = Some(step);
            }
        }
        let anchor = round_start.or_else(|| recurring.and_then(switch));
        let starts_round = |step: &Step| match round_start {
            Some(actor) => switch(step) == Some(actor),
            None => {
                recurring.is_some_and(|s| switch(step).is_some() && s.loc.offset == step.loc.offset)
            }
        };
        let report = &self.verification;
        let status = if report.success && report.execution_completed {
            "verified"
        } else {
            "verified rejection"
        };
        let mut text = format!("Seed {} · {status}", report.seed);
        if let Some(actor) = anchor {
            write!(text, " · rounds on {actor}").unwrap();
        }
        text.push('\n');
        let mut round = 0;
        for (index, steps) in self
            .steps
            .chunk_by(|_, next| switch(next).is_none())
            .enumerate()
        {
            let first = &steps[0];
            if starts_round(first) {
                round += 1;
                writeln!(text, "\nRound {round}").unwrap();
            } else if index == 0 {
                text.push_str(if anchor.is_some() {
                    "\nOpening\n"
                } else {
                    "\nRotation\n"
                });
            }
            let actor = switch(first).unwrap_or(&self.initial_actor);
            writeln!(text, "  {actor:<12} {}", visit(steps)).unwrap();
        }
        if let Some(actor) = round_start
            && round == 0
        {
            return Err(format!("No switch to '{actor}' in this rotation."));
        }
        Ok(text)
    }
}
