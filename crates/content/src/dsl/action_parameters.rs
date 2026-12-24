//! Shared scalar authoring rules; combat eligibility remains with content.
use super::{
    Expression, ExpressionKind,
    configuration::failure,
    evaluate::{Bindings, Evaluator, Value},
    validation::Diagnostic,
};

pub(super) fn scalar_key(action: &str, key: &str) -> bool {
    if matches!(key, "hold" | "after" | "height_bonus%") {
        return true;
    }
    if action == "plunge" {
        return key == "airtime";
    }
    matches!(
        key,
        "moving" | "stocks" | "approach" | "parry" | "landing" | "launchable"
    ) || action == "dash" && matches!(key, "critical" | "back")
}

pub(super) fn check_scalar(action: &str, key: &str, value: &Value) -> Result<(), String> {
    match key {
        "after" | "hold" => value.number()?.to_microseconds().map(|_| ()),
        "stocks" => stocks(value).map(|_| ()),
        "landing" => branch_landing(value).map(|_| ()),
        "airtime" => plunge_airtime(value).map(|_| ()),
        "height_bonus%" if action == "plunge" => plunge_height(value).map(|_| ()),
        "height_bonus%" => branch_height(value).map(|_| ()),
        "launchable" => boolean(value, key).map(|_| ()),
        _ => boolean(value, &format!("{action} {key}")).map(|_| ()),
    }
}

pub(crate) fn plunge_airtime(value: &Value) -> Result<u64, String> {
    let duration = value.number()?.to_microseconds()?;
    if duration == 0 {
        return Err("plunge airtime must be positive.".into());
    }
    Ok(duration)
}

pub(crate) fn plunge_height(value: &Value) -> Result<crate::formula::Ratio, String> {
    let (numerator, denominator) = value.number()?.to_safe_ratio()?;
    if numerator > denominator {
        return Err("plunge height_bonus% must be within 0..1.".into());
    }
    Ok(crate::formula::Ratio {
        numerator,
        denominator,
    })
}

fn target_index(index: u64, target_count: usize) -> Result<usize, String> {
    if index < target_count as u64
        && let Ok(target) = usize::try_from(index)
    {
        Ok(target)
    } else {
        Err(format!("Unknown target 't{index}'."))
    }
}

pub(crate) fn target_name(name: &str, target_count: usize) -> Result<usize, String> {
    let index = name
        .strip_prefix('t')
        .and_then(|digits| digits.parse::<u64>().ok())
        .filter(|index| name == format!("t{index}"))
        .ok_or("target requires a dummy identifier tN.")?;
    target_index(index, target_count)
}

pub(super) fn declaration_target(
    expression: &Expression,
    target_count: usize,
    constants: &Bindings,
    evaluator: &mut Evaluator,
) -> Result<usize, Diagnostic> {
    match &expression.kind {
        ExpressionKind::Identifier(name) => target_name(name, target_count),
        _ => evaluator
            .evaluate(expression, constants)?
            .number()
            .and_then(|number| number.to_safe_integer())
            .and_then(|index| target_index(index, target_count)),
    }
    .map_err(|error| failure(error, &expression.range))
}

pub(crate) fn target(expression: &super::Expression, count: usize) -> Result<usize, String> {
    let super::ExpressionKind::Identifier(name) = &expression.kind else {
        return Err("target requires a dummy identifier tN.".into());
    };
    target_name(name, count)
}

pub(crate) fn boolean(value: &Value, label: &str) -> Result<bool, String> {
    match value {
        Value::Boolean(flag) => return Ok(*flag),
        Value::Number(number) => match number.to_safe_integer() {
            Ok(0) => return Ok(false),
            Ok(1) => return Ok(true),
            _ => {}
        },
        _ => {}
    }
    Err(format!("{label} must be true or false (0 or 1)."))
}

pub(crate) fn stocks(value: &Value) -> Result<u8, String> {
    let count = value
        .number()
        .and_then(|number| number.to_safe_integer())
        .map_err(|message| format!("stocks: {message}"))?;
    u8::try_from(count).map_err(|_| "stocks exceed the supported integer count range.".into())
}

pub(crate) fn branch_landing(value: &Value) -> Result<u64, String> {
    let duration = value.number()?.to_microseconds()?;
    if duration == 0 {
        return Err("Branch landing must be positive.".into());
    }
    Ok(duration)
}

pub(crate) fn branch_height(value: &Value) -> Result<crate::formula::Ratio, String> {
    let (numerator, denominator) = value.number()?.to_safe_ratio()?;
    if numerator > denominator {
        return Err("Branch height_bonus% must be within0..1.".into());
    }
    Ok(crate::formula::Ratio {
        numerator,
        denominator,
    })
}

/// Source shape and units only; the owner validates Branch eligibility and gates.
pub(crate) fn branch(
    params: &[(&str, Value)],
    has_hold: bool,
) -> Result<Option<crate::simulation::GameBranchInput>, String> {
    let mut launchable = None;
    let mut landing = None;
    let mut height = None;
    for (key, value) in params {
        match *key {
            "launchable" => launchable = Some(boolean(value, "launchable")?),
            "landing" => landing = Some(branch_landing(value)?),
            "height_bonus%" => height = Some(branch_height(value)?),
            _ => {}
        }
    }
    if launchable.is_none() && landing.is_none() && height.is_none() {
        return Ok(None);
    }
    if !has_hold {
        return Err("Branch choices require an explicit hold duration.".into());
    }
    Ok(Some(crate::simulation::GameBranchInput {
        can_be_launched: launchable.ok_or("Branch requires launchable.")?,
        landing_delay_us: landing.ok_or("Branch requires landing.")?,
        height_bonus: height.unwrap_or_else(crate::formula::Ratio::zero),
    }))
}

pub(crate) fn linko_sync(
    config: &super::configuration::CompiledConfiguration,
    owner: usize,
    action: &str,
    value: &super::evaluate::Value,
) -> Result<Vec<Option<usize>>, String> {
    if config.actors[owner].actor.character_id != "character:1072"
        || !matches!(action, "skill" | "burst")
    {
        return Err("sync is only supported by Linko's skill and burst.".into());
    }
    let super::evaluate::Value::Text(names) = value else {
        return Err("sync requires a quoted selection.".into());
    };
    if names.is_empty() && action == "burst" {
        return Ok(Vec::new());
    }
    let mut selections = Vec::new();
    for name in names.split(',').map(str::trim) {
        let selection = if name == "xiaozhen" && action == "skill" {
            None
        } else {
            Some(
                config
                    .actors
                    .iter()
                    .position(|actor| actor.name == name)
                    .filter(|&index| index != owner)
                    .ok_or_else(|| format!("Unknown or ineligible Linko sync partner '{name}'."))?,
            )
        };
        if selections.contains(&selection) {
            return Err("Linko cannot select the same sync partner twice.".into());
        }
        selections.push(selection);
    }
    if selections.len() > if action == "skill" { 1 } else { 3 } {
        return Err("Linko's skill takes one selection and her burst takes up to three.".into());
    }
    Ok(selections)
}
