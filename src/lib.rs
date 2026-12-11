//! Викторина к годовщине.
//!
//! * [`model`] — правила игры, без браузера;
//! * [`content`] — карточки из `content.toml`;
//! * [`season`] — времена года;
//! * [`components`] — то, что видно на экране: сцена на фоне и карточка игры поверх;
//! * [`sprites`] — графика;
//! * [`browser`] — сохранение прогресса;
//! * [`texts`] — надписи интерфейса.

pub mod browser;
pub mod components;
pub mod content;
pub mod model;
pub mod season;
pub mod sprites;
pub mod texts;

use components::{GameCard, Scene, SeasonSwitch, TopBar};
use content::Content;
use leptos::prelude::*;
use model::{GameState, Msg, Phase};
use season::Season;

/// Корень приложения. `initial` — состояние, с которого начать
/// (сохранённая игра или нужный экран для снимка в `examples/snapshot.rs`).
#[component]
pub fn App(#[prop(optional)] initial: Option<GameState>) -> impl IntoView {
    let content = StoredValue::new(Content::load());
    let total = content.with_value(|c| c.cards.len());

    let state = RwSignal::new(initial.unwrap_or_default());
    let dispatch = Callback::new(move |msg: Msg| state.update(|s| s.apply(msg, total)));

    // Любое изменение состояния сразу сохраняется.
    Effect::new(move |_| state.with(browser::save));

    // На заставке сезон берётся по сегодняшней дате, во время раунда —
    // по месяцу фотографии, а итоги (годовщина в декабре) всегда зимой.
    // Ручной выбор важнее.
    let today = browser::current_month()
        .or_else(|| content.with_value(|c| c.cards.first().map(|card| card.month)))
        .unwrap_or(1);
    let season = Memo::new(move |_| {
        state.with(|s| {
            s.season_override.unwrap_or_else(|| match s.phase {
                Phase::Round { index, .. } => content.with_value(|c| c.cards[index].season()),
                Phase::Finale | Phase::Prize => Season::Winter,
                Phase::Intro => Season::from_month(today),
            })
        })
    });

    // Финал празднуем вечером, с салютом; всё остальное время — день.
    let time_of_day = Memo::new(move |_| {
        if state.with(|s| matches!(s.phase, Phase::Finale | Phase::Prize)) {
            "evening"
        } else {
            "day"
        }
    });

    view! {
        <main class="app" data-season=move || season.get().slug() data-time=move || time_of_day.get()>
            <Scene />
            <TopBar state=state total=total />
            <GameCard state=state dispatch=dispatch content=content />
            <SeasonSwitch state=state season=season dispatch=dispatch />
        </main>
    }
}
