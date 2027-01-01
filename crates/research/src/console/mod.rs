//! Native authoring helper. Its only connection to a build is the DSL it prints.
mod data;
mod stats;
#[cfg(test)]
mod tests;

use data::{Board, Console, SHAPES, Shape};
use ntesim_data::set_definitions::SETS;
use serde_json::{Value, json};

#[derive(Clone, Copy, Debug)]
struct Placement {
    shape: Shape,
    mask: u32,
}

fn board_mask(board: Board) -> u32 {
    board
        .iter()
        .flat_map(|row| row.bytes())
        .enumerate()
        .filter(|&(_, cell)| cell == b'.')
        .fold(0, |mask, (i, _)| mask | (1 << i))
}

// Index legal translations by their first occupied cell. This also handles
// shapes whose top left corner is empty without adding implicit rotations.
fn placements(board: u32) -> [Vec<Placement>; 25] {
    let mut starts = std::array::from_fn(|_| Vec::new());
    for shape in SHAPES {
        for row in 0..5 {
            for col in 0..5 {
                let mut mask = 0u32;
                for &(r, c) in shape.cells() {
                    if row + r >= 5 || col + c >= 5 {
                        mask = 0;
                        break;
                    }
                    mask |= 1 << ((row + r) * 5 + col + c);
                }
                if mask != 0 && mask & board == mask {
                    starts[mask.trailing_zeros() as usize].push(Placement { shape, mask });
                }
            }
        }
    }
    starts
}

fn fill(
    free: u32,
    starts: &[Vec<Placement>; 25],
    required: u16,
    fillers: [u8; 3],
    path: &mut Vec<Placement>,
) -> bool {
    if free == 0 {
        return required == 0 && fillers == [0; 3];
    }
    for &piece in &starts[free.trailing_zeros() as usize] {
        if piece.mask & free != piece.mask {
            continue;
        }
        let bit = 1 << piece.shape as u16;
        let mut left = fillers;
        // Copies of the same shape are interchangeable. The first satisfies
        // the cartridge and subsequent copies spend the filler allowance.
        if required & bit == 0 {
            let count = &mut left[piece.shape.cells().len() - 2];
            if *count == 0 {
                continue;
            }
            *count -= 1;
        }
        path.push(piece);
        if fill(free ^ piece.mask, starts, required & !bit, left, path) {
            return true;
        }
        path.pop();
    }
    false
}

fn pack(
    console: &Console,
    shapes: [Shape; 4],
    count: u32,
) -> Result<(Vec<Shape>, Vec<Placement>), String> {
    let board = board_mask(console.board);
    let starts = placements(board);
    let mut candidates = Vec::new();
    for subset in 1u8..16 {
        if subset.count_ones() != count {
            continue;
        }
        let mut sizes = [0u8; 3];
        let mut required = Vec::new();
        let mut free = board.count_ones() as u8;
        for (i, shape) in shapes.iter().enumerate() {
            if subset & (1 << i) != 0 {
                required.push(*shape);
                let size = shape.cells().len();
                sizes[size - 2] += 1;
                free = free.saturating_sub(size as u8);
            }
        }
        // Rank complete layouts across all pairs before trying placements.
        for iv in 0..=free / 4 {
            let left = free - 4 * iv;
            for iii in 0..=left / 3 {
                let rest = left - 3 * iii;
                if rest.is_multiple_of(2) {
                    let mix = [rest / 2, iii, iv];
                    let index = console.size - 2;
                    let score = (sizes[index] + mix[index], sizes[0] + mix[0]);
                    candidates.push((score, required.clone(), mix));
                }
            }
        }
    }
    candidates.sort_by_key(|(score, ..)| std::cmp::Reverse(*score));
    let mut path = Vec::new();
    for (_, required, mix) in candidates {
        let mask = required
            .iter()
            .fold(0u16, |mask, &s| mask | (1 << s as u16));
        if fill(board, &starts, mask, mix, &mut path) {
            return Ok((required, path));
        }
    }
    Err("no full console layout activates the requested cartridge shapes".into())
}

pub fn plan(
    character: &str,
    cartridge: &str,
    count: u32,
    recipe: Option<&str>,
    main: Option<&str>,
) -> Result<Value, String> {
    if !matches!(count, 2 | 4) {
        return Err("cartridge count must be 2 or 4".into());
    }
    let console = data::console(character)?;
    let set = SETS
        .iter()
        .find(|set| {
            set.title
                .to_ascii_lowercase()
                .replace(|c: char| !c.is_ascii_alphanumeric(), "")
                == cartridge
        })
        .ok_or_else(|| format!("unknown cartridge: {cartridge}"))?;
    let required = data::required(set.native_id)?;
    let (required, pieces) = pack(&console, required, count)?;
    let mut grid = [['#'; 5]; 5];
    let mut legend = serde_json::Map::new();
    let mut counts = [0; 3];
    for (i, piece) in pieces.iter().enumerate() {
        let label = char::from(b'A' + i as u8);
        for cell in 0..25 {
            if piece.mask & (1 << cell) != 0 {
                grid[cell / 5][cell % 5] = label;
            }
        }
        counts[piece.shape.cells().len() - 2] += 1;
        legend.insert(label.to_string(), json!(piece.shape));
    }
    Ok(json!({
        "character": character,
        "cartridge": cartridge,
        "required_shapes": required,
        "grid": grid.map(|row| row.iter().collect::<String>()),
        "modules": legend,
        "counts": {"II": counts[0], "III": counts[1], "IV": counts[2]},
        "stats": stats::project(character, &console, counts, recipe, main)?,
        "add_cartridge": format!("{character} add cartridge={cartridge} count={count};"),
    }))
}
