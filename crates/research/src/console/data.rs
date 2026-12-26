//! Planning inputs only. The script compiler never infers a layout from a set.
use serde::Serialize;

pub(super) type Board = [&'static str; 5];

// DT_CharacterEquipmentSlotsData, excluding the blocked outer border.
const RECTANGLE: Board = ["#####", ".....", ".....", ".....", "....."];
const OFFSET: Board = ["....#", "....#", "..#..", "#....", "#...."];
const NOTCHED: Board = ["..#..", ".....", ".....", "#...#", "#...#"];
const STEPPED: Board = ["#....", ".....", "...#.", "..##.", "....#"];

pub(super) struct Console {
    pub board: Board,
    pub size: usize,
    pub stat: &'static str,
    pub basis_points: u32,
}

// OwnerGridCount and ModifyPropID -> DT_EquipmentModifySlotsEffect.
pub(super) fn console(slug: &str) -> Result<Console, String> {
    let (board, size, stat, basis_points) = match slug {
        "nanally" | "jiuyuan" => (RECTANGLE, 2, "cr%", 600),
        "fadia" => (OFFSET, 2, "hp%", 600),
        "nitsa" => (STEPPED, 2, "atk%", 750),
        "mint" | "baicang" => (STEPPED, 3, "cr%", 750),
        "blackbird" | "elyms" => (OFFSET, 3, "cr%", 800),
        "exe" => (NOTCHED, 3, "cr%", 800),
        "linko" => (STEPPED, 3, "cr%", 800),
        "chaos" | "zankou" => (STEPPED, 3, "cd%", 1600),
        "shinku" => (RECTANGLE, 3, "cd%", 1600),
        "akane" => (RECTANGLE, 3, "atk%", 1000),
        "aurelia" | "hathor" | "zero" => (OFFSET, 3, "atk%", 1000),
        "haniel" | "iroi" => (NOTCHED, 3, "atk%", 1000),
        "skia" => (STEPPED, 3, "atk%", 1000),
        "adler" => (NOTCHED, 3, "def%", 1200),
        "edgar" => (RECTANGLE, 3, "hp%", 1000),
        "daffodil" => (OFFSET, 3, "chaos%", 1000),
        "lacrimosa" => (RECTANGLE, 3, "chaos%", 1000),
        "chiz" => (STEPPED, 3, "cosmos%", 1000),
        "hotori" => (NOTCHED, 3, "cosmos%", 1000),
        "sakiri" => (NOTCHED, 3, "incantation%", 900),
        _ => return Err(format!("unknown console character: {slug}")),
    };
    Ok(Console {
        board,
        size,
        stat,
        basis_points,
    })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
pub(super) enum Shape {
    Hen2,
    Shu2,
    Hen3,
    Shu3,
    ZhiJiao1,
    ZhiJiao2,
    ZhiJiao3,
    ZhiJiao4,
    Hen4,
    Shu4,
    Z3,
    Z4,
}
use Shape::*;

pub(super) const SHAPES: [Shape; 12] = [
    Hen2, Shu2, Hen3, Shu3, ZhiJiao1, ZhiJiao2, ZhiJiao3, ZhiJiao4, Hen4, Shu4, Z3, Z4,
];

impl Shape {
    // DT_EquipmentShapeFeatureData offsets normalized to the bounding box.
    pub fn cells(self) -> &'static [(usize, usize)] {
        match self {
            Hen2 => &[(0, 0), (0, 1)],
            Shu2 => &[(0, 0), (1, 0)],
            Hen3 => &[(0, 0), (0, 1), (0, 2)],
            Shu3 => &[(0, 0), (1, 0), (2, 0)],
            ZhiJiao1 => &[(0, 0), (1, 0), (1, 1)],
            ZhiJiao2 => &[(0, 0), (0, 1), (1, 0)],
            ZhiJiao3 => &[(0, 0), (0, 1), (1, 1)],
            ZhiJiao4 => &[(0, 1), (1, 0), (1, 1)],
            Hen4 => &[(0, 0), (0, 1), (0, 2), (0, 3)],
            Shu4 => &[(0, 0), (1, 0), (2, 0), (3, 0)],
            Z3 => &[(0, 1), (0, 2), (1, 0), (1, 1)],
            Z4 => &[(0, 1), (1, 0), (1, 1), (2, 0)],
        }
    }
}

// DT_EquipmentSuitData.SuitGeometryCondition, indexed by native set identity.
pub(super) fn required(id: &str) -> Result<[Shape; 4], String> {
    Ok(match id {
        "Suit1" => [Shu2, ZhiJiao2, ZhiJiao4, Hen4],
        "Suit2" => [Hen2, Shu3, ZhiJiao1, Z4],
        "Suit3" => [Shu2, Shu3, ZhiJiao2, Z4],
        "Suit4" => [Shu2, Hen3, ZhiJiao4, Z3],
        "Suit5" => [Hen2, Hen3, ZhiJiao3, Z3],
        "Suit6" => [Hen2, ZhiJiao1, ZhiJiao3, Shu4],
        "Suit7" => [Hen3, Shu3, ZhiJiao3, ZhiJiao4],
        "Suit8" => [Hen2, Shu2, Hen4, Z4],
        "Suit9" => [Hen3, Shu3, ZhiJiao1, ZhiJiao2],
        "Suit10" => [Hen2, Shu2, Hen4, Z3],
        "Suit11" => [ZhiJiao1, ZhiJiao2, ZhiJiao3, ZhiJiao4],
        "Suit12" => [Hen2, Shu2, Shu4, Z4],
        _ => return Err(format!("missing module requirements for {id}")),
    })
}
