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

fn pack(console: &Console, shapes: [Shape; 4]) -> Result<Vec<Placement>, String> {
    let board = board_mask(console.board);
    let starts = placements(board);
    let required = shapes.iter().fold(0u16, |mask, &s| mask | (1 << s as u16));
    // Four required shapes occupy 12 cells. These are all partitions of the
    // other eight cells into modules of sizes II, III and IV respectively.
    let mut mixes = [[4, 0, 0], [1, 2, 0], [2, 0, 1], [0, 0, 2]];
    mixes.sort_by_key(|mix| std::cmp::Reverse((mix[console.size - 2], mix[0])));
    let mut path = Vec::new();
    for mix in mixes {
        if fill(board, &starts, required, mix, &mut path) {
            return Ok(path);
        }
    }
    Err("no full console layout activates all four cartridge shapes".into())
}

pub fn plan(
    character: &str,
    cartridge: &str,
    recipe: Option<&str>,
    main: Option<&str>,
) -> Result<Value, String> {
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
    let pieces = pack(&console, required)?;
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
        "add_cartridge": format!("{character} add cartridge={cartridge} count=4;"),
    }))
}
