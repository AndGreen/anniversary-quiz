//! Счёт сверху и переключатель времени года снизу.

use crate::model::{GameState, Msg, Phase};
use crate::season::Season;
use crate::sprites::{self, pixel_svg};
use crate::texts;
use leptos::prelude::*;

/// Табличка со счётом «угадано : не угадано» и точки-месяцы под ней.
#[component]
pub fn TopBar(state: RwSignal<GameState>, total: usize) -> impl IntoView {
    let guessed = Memo::new(move |_| state.with(|s| s.guessed()));
    let missed = Memo::new(move |_| state.with(|s| s.missed()));

    let dot_class = move |i: usize| {
        state.with(|s| match s.results.get(i) {
            Some(true) => "dot dot--yes",
            Some(false) => "dot dot--no",
            None if matches!(s.phase, Phase::Round { index, .. } if index == i) => "dot dot--now",
            None => "dot",
        })
    };

    view! {
        <header class="topbar">
            <div class="score pixel-box" role="status" aria-label="Счёт: угадано и не угадано">
                <span class="score__side score__side--yes">
                    <span class="icon" inner_html=pixel_svg(sprites::HEART)></span>
                    <b>{guessed}</b>
                </span>
                <span class="score__colon">":"</span>
                <span class="score__side score__side--no">
                    <b>{missed}</b>
                    <span class="icon" inner_html=pixel_svg(sprites::CROSS)></span>
                </span>
            </div>
            <ol class="progress" aria-hidden="true">
                {(0..total)
                    .map(|i| view! { <li class=move || dot_class(i)></li> })
                    .collect_view()}
            </ol>
        </header>
    }
}

/// Четыре кнопки сезонов и «авто» (сезон по месяцу фотографии).
#[component]
pub fn SeasonSwitch(
    state: RwSignal<GameState>,
    season: Memo<Season>,
    dispatch: Callback<Msg>,
) -> impl IntoView {
    let is_auto = move || state.with(|s| s.season_override.is_none());

    view! {
        <nav class="seasons pixel-box" aria-label="Время года">
            {Season::ALL
                .into_iter()
                .map(|s| {
                    let icon = match s {
                        Season::Winter => sprites::SNOWFLAKE,
                        Season::Spring => sprites::FLOWER,
                        Season::Summer => sprites::SUN,
                        Season::Autumn => sprites::LEAF,
                    };
                    view! {
                        <button
                            type="button"
                            class=format!("season season--{}", s.slug())
                            class:is-active=move || season.get() == s
                            title=s.title()
                            aria-label=s.title()
                            on:click=move |_| dispatch.run(Msg::SetSeason(Some(s)))
                            inner_html=pixel_svg(icon)
                        ></button>
                    }
                })
                .collect_view()}
            <button
                type="button"
                class="season season--auto"
                class:is-active=is_auto
                title="Сезон по месяцу фотографии"
                on:click=move |_| dispatch.run(Msg::SetSeason(None))
            >
                {texts::SEASON_AUTO}
            </button>
        </nav>
    }
}
