//! Счёт сверху и переключатель времени года снизу.

use crate::model::{GameState, Msg, Phase, HINT_LIMIT};
use crate::season::Season;
use crate::sprites::{self, pixel_svg};
use crate::texts;
use leptos::prelude::*;

/// Табличка со счётом «угадано : не угадано», точки-месяцы под ней
/// и лампочки-подсказки (горят оставшиеся, видны только во время игры).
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

    let hints_left = Memo::new(move |_| state.with(|s| s.hints_left()));
    let in_round = Memo::new(move |_| state.with(|s| matches!(s.phase, Phase::Round { .. })));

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
            <Show when=move || in_round.get()>
                <div
                    class="hints pixel-box"
                    role="status"
                    aria-label=move || texts::hints_left_label(hints_left.get())
                    title=move || texts::hints_left_label(hints_left.get())
                >
                    <span class="hints__label" aria-hidden="true">{texts::HINTS}</span>
                    {(0..HINT_LIMIT)
                        .map(|i| {
                            view! {
                                <span
                                    class=move || {
                                        if i < hints_left.get() {
                                            "icon hints__bulb"
                                        } else {
                                            "icon hints__bulb is-used"
                                        }
                                    }
                                    aria-hidden="true"
                                    inner_html=pixel_svg(sprites::BULB)
                                ></span>
                            }
                        })
                        .collect_view()}
                </div>
            </Show>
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
