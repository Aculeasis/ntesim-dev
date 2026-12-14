//! Cumulative DT_PukalandTrainingModifyData rows, indexed by Boot Camp level.
use crate::native::Scalar;

pub const MAX_LEVEL: u8 = 20;

// Flat points except for the two critical fractions in thousandths.
const PROPERTIES: [(&str, u128); 7] = [
    ("AtkAdd", 1),
    ("DefAdd", 1),
    ("HPMaxAdd", 1),
    ("CritBase", 1000),
    ("CritDamageBase", 1000),
    ("MagBase", 1),
    ("UnbalIntensityBase", 1),
];

const LEVELS: [[u16; PROPERTIES.len()]; MAX_LEVEL as usize + 1] = [
    [0, 0, 0, 0, 0, 0, 0],
    [2, 0, 0, 1, 0, 0, 0],
    [2, 2, 0, 1, 2, 0, 0],
    [2, 2, 20, 1, 2, 1, 0],
    [2, 2, 20, 2, 2, 1, 1],
    [7, 7, 100, 7, 12, 3, 3],
    [7, 9, 100, 7, 12, 4, 3],
    [7, 9, 120, 7, 12, 4, 4],
    [7, 11, 120, 8, 12, 4, 4],
    [9, 11, 120, 8, 14, 4, 4],
    [14, 16, 200, 13, 24, 6, 6],
    [14, 16, 220, 13, 24, 6, 7],
    [14, 16, 240, 14, 24, 6, 7],
    [16, 16, 240, 14, 26, 6, 7],
    [16, 18, 240, 14, 26, 7, 7],
    [21, 23, 320, 19, 36, 9, 9],
    [23, 23, 320, 19, 38, 9, 9],
    [23, 25, 320, 19, 40, 9, 9],
    [23, 25, 340, 19, 40, 10, 9],
    [23, 25, 340, 20, 40, 10, 10],
    [28, 30, 420, 25, 50, 12, 12],
];

pub fn level(value: u64) -> Result<u8, String> {
    if value > u64::from(MAX_LEVEL) {
        return Err(format!("puka must be between 0 and {MAX_LEVEL}."));
    }
    Ok(value as u8)
}

pub(crate) fn modifiers(rank: u8) -> Result<impl Iterator<Item = (&'static str, Scalar)>, String> {
    let row = LEVELS[usize::from(level(rank.into())?)];
    Ok(PROPERTIES
        .into_iter()
        .zip(row)
        .filter(|&(_, value)| value != 0)
        .map(|((key, scale), value)| (key, Scalar::new(value.into(), scale))))
}
