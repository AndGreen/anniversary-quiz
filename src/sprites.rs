//! Графика. Сцена нарисована вектором: это обычные SVG-файлы из
//! `assets/sprites`, их можно править в любом редакторе. Они вставляются
//! в страницу как есть, поэтому цвета задаются из CSS по сезону.
//! Значки интерфейса — пиксельные, они описаны прямо здесь «по клеточкам».

pub const HOUSE: &str = include_str!("../assets/sprites/house.svg");
pub const WREATH: &str = include_str!("../assets/sprites/wreath.svg");
pub const TREE: &str = include_str!("../assets/sprites/tree.svg");
pub const PINE: &str = include_str!("../assets/sprites/pine.svg");
pub const XMAS_TREE: &str = include_str!("../assets/sprites/xmas-tree.svg");
pub const MULLED_WINE: &str = include_str!("../assets/sprites/mulled-wine.svg");
pub const PUMPKINS: &str = include_str!("../assets/sprites/pumpkins.svg");
pub const FLOWERS: &str = include_str!("../assets/sprites/flowers.svg");
pub const HILLS_BACK: &str = include_str!("../assets/sprites/hills-back.svg");
pub const HILLS_FRONT: &str = include_str!("../assets/sprites/hills-front.svg");

/// Пиксельный значок: `#` — основной цвет (берётся из `color`),
/// `o` — дополнительный (`--px-b`), остальное прозрачно.
pub type Bitmap = &'static [&'static str];

pub const HEART: Bitmap = &[
    ".##...##.",
    "####.####",
    "#########",
    "#########",
    ".#######.",
    "..#####..",
    "...###...",
    "....#....",
];

pub const CROSS: Bitmap = &[
    "##....##", "###..###", ".######.", "..####..", "..####..", ".######.", "###..###", "##....##",
];

/// Лампочка-подсказка: `o` — цоколь.
pub const BULB: Bitmap = &[
    "..###..",
    ".#####.",
    "#######",
    "#######",
    "#######",
    ".#####.",
    "..###..",
    "..ooo..",
    "..ooo..",
];

pub const SNOWFLAKE: Bitmap = &[
    "....#....",
    ".#.###.#.",
    "..#.#.#..",
    ".#.###.#.",
    "#########",
    ".#.###.#.",
    "..#.#.#..",
    ".#.###.#.",
    "....#....",
];

pub const FLOWER: Bitmap = &[
    "..##.##..",
    ".#######.",
    ".###o###.",
    "..#ooo#..",
    ".###o###.",
    ".#######.",
    "..##.##..",
];

pub const SUN: Bitmap = &[
    "....#....",
    ".#.....#.",
    "...###...",
    "..#####..",
    "#.#####.#",
    "..#####..",
    "...###...",
    ".#.....#.",
    "....#....",
];

pub const LEAF: Bitmap = &[
    "....####", "..######", ".#######", ".######.", "######..", ".####...", "o.......", "o.......",
];

/// Превращает рисунок «по клеточкам» в SVG. Соседние клетки одного цвета
/// в строке сливаются в один прямоугольник.
pub fn pixel_svg(bitmap: Bitmap) -> String {
    let width = bitmap
        .iter()
        .map(|row| row.chars().count())
        .max()
        .unwrap_or(0);
    let mut svg = format!(
        r#"<svg class="px" viewBox="0 0 {width} {}" shape-rendering="crispEdges" xmlns="http://www.w3.org/2000/svg">"#,
        bitmap.len()
    );
    for (y, row) in bitmap.iter().enumerate() {
        let cells: Vec<char> = row.chars().collect();
        let mut x = 0;
        while x < cells.len() {
            let cell = cells[x];
            let mut run = 1;
            while x + run < cells.len() && cells[x + run] == cell {
                run += 1;
            }
            let class = match cell {
                '#' => Some("px-a"),
                'o' => Some("px-b"),
                _ => None,
            };
            if let Some(class) = class {
                svg.push_str(&format!(
                    r#"<rect class="{class}" x="{x}" y="{y}" width="{run}" height="1"/>"#
                ));
            }
            x += run;
        }
    }
    svg.push_str("</svg>");
    svg
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixel_svg_merges_runs_and_skips_empty_cells() {
        let svg = pixel_svg(&["##.o", "...."]);
        assert!(svg.contains(r#"viewBox="0 0 4 2""#));
        assert!(svg.contains(r#"<rect class="px-a" x="0" y="0" width="2" height="1"/>"#));
        assert!(svg.contains(r#"<rect class="px-b" x="3" y="0" width="1" height="1"/>"#));
        assert_eq!(svg.matches("<rect").count(), 2);
    }

    #[test]
    fn bitmaps_are_rectangular() {
        for bitmap in [HEART, CROSS, SNOWFLAKE, FLOWER, SUN, LEAF] {
            let width = bitmap[0].len();
            assert!(bitmap.iter().all(|row| row.len() == width));
        }
    }
}
