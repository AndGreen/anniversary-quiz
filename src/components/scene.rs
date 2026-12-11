//! Фон: небо, холмы, лесок и домик с венком на двери.
//!
//! Здесь нет ни одной проверки сезона: в разметке всегда лежат все детали
//! (ёлка, глинтвейн, тыквы, цветы), а CSS показывает нужные по атрибуту
//! `data-season` на корневом элементе и перекрашивает остальное.
//! Так же устроен вечер в финале: закатное небо и салют лежат в разметке
//! всегда, а включаются атрибутом `data-time="evening"`.

use crate::sprites;
use leptos::prelude::*;

/// Деревья леска слева направо: (вид, номер для CSS).
const GROVE: [(&str, u8); 9] = [
    ("pine", 1),
    ("tree", 1),
    ("tree", 2),
    ("pine", 2),
    ("tree", 3),
    ("tree", 4),
    ("pine", 3),
    ("tree", 5),
    ("pine", 4),
];

/// Сколько всего «частиц» в воздухе: снежинок, лепестков, листьев.
/// Летом первые из них становятся бабочками, остальные скрыты.
const PARTICLES: u32 = 26;

/// Залпы салюта. Где и когда взрывается каждый — в CSS (`.fw--N`).
const FIREWORKS: u32 = 7;
/// Искры в одном залпе, разлетаются по кругу двумя кольцами.
const SPARKS: u32 = 20;

#[component]
pub fn Scene() -> impl IntoView {
    view! {
        <div class="scene" aria-hidden="true">
            <div class="dusk"></div>
            <div class="sun"></div>
            <div class="cloud cloud--1"></div>
            <div class="cloud cloud--2"></div>
            <div class="cloud cloud--3"></div>

            // Салют стоит перед холмами: ракеты взлетают из-за них.
            <div class="fireworks">
                {(1..=FIREWORKS)
                    .map(|n| {
                        view! {
                            <div class=format!("fw fw--{n}")>
                                <span class="fw__rocket"></span>
                                <span class="fw__burst">
                                    {(0..SPARKS)
                                        .map(|i| view! { <i style=format!("--a:{}deg", i * 360 / SPARKS)></i> })
                                        .collect_view()}
                                </span>
                            </div>
                        }
                    })
                    .collect_view()}
            </div>

            <div class="hills hills--back" inner_html=sprites::HILLS_BACK></div>
            <div class="hills hills--front" inner_html=sprites::HILLS_FRONT></div>

            <div class="grove">
                {GROVE
                    .into_iter()
                    .map(|(kind, n)| {
                        let svg = if kind == "pine" { sprites::PINE } else { sprites::TREE };
                        view! { <div class=format!("sprite {kind} {kind}--{n}") inner_html=svg></div> }
                    })
                    .collect_view()}
            </div>

            <div class="ground"></div>

            <div class="homestead">
                <div class="sprite xmas-tree" inner_html=sprites::XMAS_TREE></div>
                <div class="house">
                    <div class="sprite house__body" inner_html=sprites::HOUSE></div>
                    <div class="sprite wreath house__wreath" inner_html=sprites::WREATH></div>
                </div>
                <div class="sprite flowers flowers--left" inner_html=sprites::FLOWERS></div>
                <div class="sprite flowers flowers--right" inner_html=sprites::FLOWERS></div>
                <div class="sprite pumpkins" inner_html=sprites::PUMPKINS></div>
                <div class="sprite mulled-wine" inner_html=sprites::MULLED_WINE></div>
            </div>

            <div class="particles">
                {(0..PARTICLES)
                    .map(|i| view! { <span class="p" style=particle_style(i)><i></i><i></i></span> })
                    .collect_view()}
            </div>
        </div>
    }
}

/// Разброс частиц по экрану. Числа псевдослучайные, но одинаковые
/// при каждом запуске, чтобы картинка не «прыгала».
fn particle_style(i: u32) -> String {
    let r = |salt: u32| -> f32 {
        let h = (i + 1)
            .wrapping_mul(2_654_435_761)
            .wrapping_add(salt.wrapping_mul(40_503))
            .rotate_left(13)
            .wrapping_mul(2_246_822_519);
        (h >> 8) as f32 / (1u32 << 24) as f32
    };
    format!(
        "--x:{:.1}%;--y:{:.1}%;--dur:{:.1}s;--delay:-{:.1}s;--size:{:.2};--drift:{:.0}px;--spin:{:.0}deg",
        r(1) * 100.0,
        r(2) * 100.0,
        9.0 + r(3) * 9.0,
        r(4) * 18.0,
        0.7 + r(5) * 0.9,
        -60.0 + r(6) * 120.0,
        180.0 + r(7) * 540.0,
    )
}

#[cfg(test)]
mod tests {
    use super::particle_style;

    #[test]
    fn particles_are_spread_out_and_stable() {
        let styles: Vec<String> = (0..super::PARTICLES).map(particle_style).collect();
        assert_eq!(
            styles,
            (0..super::PARTICLES)
                .map(particle_style)
                .collect::<Vec<_>>()
        );
        let unique: std::collections::HashSet<&String> = styles.iter().collect();
        assert_eq!(unique.len(), styles.len());
    }
}
