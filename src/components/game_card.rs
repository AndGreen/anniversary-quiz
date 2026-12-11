//! Карточка игры, которая висит поверх сцены.
//! Внутри неё сменяются три экрана: заставка, раунд и финал.

use super::Photo;
use crate::content::Content;
use crate::model::{GameState, Msg, Phase, Stage};
use crate::sprites::{self, pixel_svg};
use crate::texts;
use leptos::prelude::*;

/// Какой экран показывать. Номер раунда входит сюда, чтобы при переходе
/// к следующей фотографии экран создавался заново (иначе новая фотография
/// на мгновение показалась бы целиком), а при раскрытии — нет.
#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Intro,
    Round(usize),
    Finale,
}

#[component]
pub fn GameCard(
    state: RwSignal<GameState>,
    dispatch: Callback<Msg>,
    content: StoredValue<Content>,
) -> impl IntoView {
    let screen = Memo::new(move |_| match state.with(|s| s.phase) {
        Phase::Intro => Screen::Intro,
        Phase::Round { index, .. } => Screen::Round(index),
        Phase::Finale => Screen::Finale,
    });

    view! {
        <section class="card pixel-box">
            {move || match screen.get() {
                Screen::Intro => view! { <Intro dispatch=dispatch content=content /> }.into_any(),
                Screen::Round(index) => {
                    view! { <Round index=index state=state dispatch=dispatch content=content /> }
                        .into_any()
                }
                Screen::Finale => {
                    view! { <Finale state=state dispatch=dispatch content=content /> }.into_any()
                }
            }}
        </section>
    }
}

/// Венок с сердечком — эмблема на заставке и в финале.
/// Это тот же венок, что висит на двери, и он так же меняется по сезону.
#[component]
fn Emblem() -> impl IntoView {
    view! {
        <div class="emblem" aria-hidden="true">
            <div class="sprite wreath" inner_html=sprites::WREATH></div>
            <span class="emblem__heart" inner_html=pixel_svg(sprites::HEART)></span>
        </div>
    }
}

#[component]
fn Intro(dispatch: Callback<Msg>, content: StoredValue<Content>) -> impl IntoView {
    let (title, subtitle) = content.with_value(|c| (c.title.clone(), c.subtitle.clone()));

    view! {
        <div class="screen intro">
            <Emblem />
            <h1 class="title">{title}</h1>
            <p class="lead">{subtitle}</p>
            <button type="button" class="btn btn--main" on:click=move |_| dispatch.run(Msg::Start)>
                {texts::START}
            </button>
        </div>
    }
}

#[component]
fn Round(
    index: usize,
    state: RwSignal<GameState>,
    dispatch: Callback<Msg>,
    content: StoredValue<Content>,
) -> impl IntoView {
    let total = content.with_value(|c| c.cards.len());
    let card = StoredValue::new(content.with_value(|c| c.cards[index].clone()));

    let revealed = Memo::new(move |_| {
        state.with(|s| {
            matches!(
                s.phase,
                Phase::Round {
                    stage: Stage::Revealed,
                    ..
                }
            )
        })
    });
    let hint_open = Memo::new(move |_| state.with(|s| s.hint_open));
    // Следующая фотография подгружается заранее, чтобы кусочек появлялся сразу.
    let next_image = content.with_value(|c| c.cards.get(index + 1).map(|next| next.image.clone()));

    view! {
        <div class="screen round">
            <header class="round__head">
                <h2 class="round__month">{card.with_value(|c| c.month_name())}</h2>
                <span class="round__count">{format!("{} / {total}", index + 1)}</span>
            </header>

            <Photo
                src=card.with_value(|c| c.image.clone())
                fragment=card.with_value(|c| c.fragment_transform())
                revealed=revealed
            />
            {next_image.map(|src| view! { <img class="preload" src=src alt="" aria-hidden="true" /> })}

            {move || {
                if revealed.get() {
                    view! {
                        <div class="step step--answer">
                            <p class="answer">{card.with_value(|c| c.answer.clone())}</p>
                            <p class="ask">{texts::ASK_RESULT}</p>
                            <div class="actions">
                                <button
                                    type="button"
                                    class="btn btn--yes"
                                    on:click=move |_| dispatch.run(Msg::Answer(true))
                                >
                                    {texts::GUESSED}
                                </button>
                                <button
                                    type="button"
                                    class="btn btn--no"
                                    on:click=move |_| dispatch.run(Msg::Answer(false))
                                >
                                    {texts::MISSED}
                                </button>
                            </div>
                        </div>
                    }
                        .into_any()
                } else {
                    view! {
                        <div class="step step--guess">
                            <p class="ask">{texts::QUESTION}</p>
                            {move || {
                                hint_open
                                    .get()
                                    .then(|| {
                                        view! {
                                            <p class="hint">
                                                <span class="hint__label">{texts::HINT}": "</span>
                                                {card.with_value(|c| c.hint.clone())}
                                            </p>
                                        }
                                    })
                            }}
                            <div class="actions">
                                <button
                                    type="button"
                                    class="btn"
                                    disabled=move || hint_open.get()
                                    on:click=move |_| dispatch.run(Msg::OpenHint)
                                >
                                    {texts::HINT}
                                </button>
                                <button
                                    type="button"
                                    class="btn btn--main"
                                    on:click=move |_| dispatch.run(Msg::Reveal)
                                >
                                    {texts::REVEAL}
                                </button>
                            </div>
                        </div>
                    }
                        .into_any()
                }
            }}
        </div>
    }
}

#[component]
fn Finale(
    state: RwSignal<GameState>,
    dispatch: Callback<Msg>,
    content: StoredValue<Content>,
) -> impl IntoView {
    let total = content.with_value(|c| c.cards.len());
    // К финалу счёт уже не меняется, растут только бонусы.
    let (guessed, missed) = state.with_untracked(|s| (s.guessed(), s.missed()));
    let bonus = Memo::new(move |_| state.with(|s| s.bonus));

    view! {
        <div class="screen finale">
            <Emblem />
            <h2 class="title title--small">{texts::FINALE_TITLE}</h2>
            <p class="final-score">
                <b class="final-score__yes">{guessed}</b>
                " : "
                <b class="final-score__no">{missed}</b>
            </p>
            <p class="lead">{texts::verdict(guessed, total)}</p>

            <div class="prize">
                <h3 class="prize__title">{texts::PRIZE_TITLE}</h3>
                <p class="prize__line">{move || texts::prize_line(guessed as u32, bonus.get())}</p>
                <div class="hearts">
                    {(0..guessed)
                        .map(|_| view! { <span class="heart" inner_html=pixel_svg(sprites::HEART)></span> })
                        .collect_view()}
                    <For each=move || 0..bonus.get() key=|i| *i let:_i>
                        <span class="heart heart--bonus" inner_html=pixel_svg(sprites::HEART)></span>
                    </For>
                </div>
            </div>

            <div class="actions">
                <button type="button" class="btn btn--main" on:click=move |_| dispatch.run(Msg::AddBonus)>
                    {texts::ADD_BONUS}
                </button>
                <button type="button" class="btn" on:click=move |_| dispatch.run(Msg::Restart)>
                    {texts::RESTART}
                </button>
            </div>
        </div>
    }
}
