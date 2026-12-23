use super::Console;
use serde_json::{Value, json};
use std::collections::BTreeMap;

// Flat points for unmarked keys, basis points for percentage keys.
type Stats = BTreeMap<&'static str, u32>;

fn decimal(key: &str, value: u32) -> String {
    if !key.ends_with('%') {
        return value.to_string();
    }
    let text = format!("{}.{:04}", value / 10000, value % 10000);
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn formatted(stats: &Stats) -> BTreeMap<&'static str, String> {
    stats
        .iter()
        .map(|(&key, &n)| (key, decimal(key, n)))
        .collect()
}

// Level 20 orange CT_EquipmentBaseAttribute core rows, in DSL units.
fn cartridge_main(main: &str) -> Result<(&'static str, u32), String> {
    Ok(match main {
        "cr" => ("cr%", 3000),
        "cd" => ("cd%", 6000),
        "atk" => ("atk%", 3750),
        "hp" => ("hp%", 3750),
        "def" => ("def%", 5250),
        "ci" => ("ci", 180),
        "bi" => ("bi", 180),
        "heal" => ("heal%", 3450),
        "anima" => ("anima%", 3750),
        "chaos" => ("chaos%", 3750),
        "cosmos" => ("cosmos%", 3750),
        "incantation" => ("incantation%", 3750),
        "lakshana" => ("lakshana%", 3750),
        "mental" => ("mental%", 3750),
        "psyche" => ("psyche%", 3750),
        _ => return Err(format!("unknown cartridge main: {main}")),
    })
}

// The comparison recipes in presets/studio/teams.md scale one line by
// occupied cells for both module stats and by 10 for the S cartridge.
fn comparison(recipe: &str, cells: u32) -> Result<Stats, String> {
    let (first, second, cartridge_second) = match recipe {
        "crit" => (("cr%", 100), ("cd%", 200), ("cd%", 200)),
        "support" => (("atk%", 125), ("cr%", 100), ("cr%", 100)),
        "ci" => (("ci", 6), ("atk%", 125), ("cr%", 100)),
        "bi" => (("bi", 6), ("atk%", 125), ("cr%", 100)),
        "hp-bi" => (("bi", 6), ("hp%", 125), ("cr%", 100)),
        _ => return Err(format!("unknown comparison recipe: {recipe}")),
    };
    let mut stats = Stats::from([("dmg%", 1000)]);
    for ((key, amount), weight) in [(first, 10 + cells), (second, cells), (cartridge_second, 10)] {
        *stats.entry(key).or_default() += amount * weight;
    }
    Ok(stats)
}

pub(super) fn project(
    character: &str,
    console: &Console,
    counts: [u32; 3],
    recipe: Option<&str>,
    main: Option<&str>,
) -> Result<Value, String> {
    let [ii, iii, iv] = counts;
    let cells = ii * 2 + iii * 3 + iv * 4;
    let module_mains = Stats::from([("atk", 21 * cells), ("hp", 280 * cells)]);
    let matching = counts[console.size - 2];
    let bonus = console.basis_points * matching;
    let mut total = module_mains.clone();
    total.insert(console.stat, bonus);
    let mut substats = Stats::new();
    if let Some(name) = recipe {
        substats = comparison(name, cells)?;
        for (&key, &amount) in &substats {
            *total.entry(key).or_default() += amount;
        }
    }
    let mut core = Stats::new();
    if let Some(name) = main {
        let (key, amount) = cartridge_main(name)?;
        core.insert(key, amount);
        *total.entry(key).or_default() += amount;
    }
    let additions = formatted(&total)
        .into_iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect::<Vec<_>>()
        .join(" ");
    Ok(json!({
        "module_mains": formatted(&module_mains),
        "specialization": {
            "stat": console.stat,
            "module_size": console.size,
            "matching_modules": matching,
            "per_module": decimal(console.stat, console.basis_points),
            "bonus": decimal(console.stat, bonus),
        },
        "cartridge_main": formatted(&core),
        "recipe": recipe,
        "useful_lines": recipe.map(|_| 3 + 2 * (ii + iii + iv)),
        "substats": formatted(&substats),
        "add_stats": format!("{character} add stats {additions};"),
    }))
}
