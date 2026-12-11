//! Карточка игры, которая висит поверх сцены.
//! Внутри неё сменяются экраны: заставка, раунд, финал со счётом и приз.

use super::{Extras, Photo, Viewer};
use crate::content::Content;
use crate::model::{GameState, Msg, Phase, Stage};
use crate::sprites::{self, pixel_svg};
use crate::texts;
use leptos::prelude::*;

/// Какой экран показывать. Номер раунда входит сюда, чтобы при переходе
/// к следующей фотографии экран перерисовывался, а при раскрытии — нет.
/// Элементы при этом переиспользуются, поэтому приближение к кусочку
/// новой фотографии отключено в CSS (см. `.photo.is-revealed .photo__img`).
#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Intro,
    Round(usize),
    Finale,
    Prize,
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
        Phase::Prize => Screen::Prize,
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
                Screen::Prize => view! { <Prize state=state dispatch=dispatch /> }.into_any(),
            }}
        </section>
    }
}

/// Венок с сердечком — эмблема на заставке, в финале и на призе.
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

    let stage = Memo::new(move |_| {
        state.with(|s| match s.phase {
            Phase::Round { stage, .. } => stage,
            _ => Stage::Fragment,
        })
    });
    let revealed = Memo::new(move |_| stage.get() != Stage::Fragment);
    let hint_open = Memo::new(move |_| state.with(|s| s.hint_open));
    let hints_left = Memo::new(move |_| state.with(|s| s.hints_left()));
    // Следующая фотография подгружается заранее, чтобы кусочек появлялся сразу.
    let next_image = content.with_value(|c| c.cards.get(index + 1).map(|next| next.image.clone()));
    let is_last = index + 1 == total;

    // Все фото карточки для просмотра на весь экран: главное и дополнительные.
    let photos = StoredValue::new(card.with_value(|c| {
        std::iter::once(c.image.clone())
            .chain(c.extras.iter().cloned())
            .collect::<Vec<_>>()
    }));
    let has_extras = photos.with_value(|p| p.len() > 1);
    let viewer = RwSignal::new(None::<usize>);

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
                on_open=Callback::new(move |()| viewer.set(Some(0)))
            />
            {next_image.map(|src| view! { <img class="preload" src=src alt="" aria-hidden="true" /> })}

            {move || match stage.get() {
                Stage::Answered => {
                    view! {
                        <div class="step step--memories">
                            <p class="answer">{card.with_value(|c| c.answer.clone())}</p>
                            {has_extras
                                .then(|| view! { <Extras photos=photos first=1 viewer=viewer /> })}
                            <div class="actions">
                                <button
                                    type="button"
                                    class="btn btn--main"
                                    on:click=move |_| dispatch.run(Msg::Next)
                                >
                                    {if is_last { texts::TO_RESULTS } else { texts::NEXT_QUESTION }}
                                </button>
                            </div>
                        </div>
                    }
                        .into_any()
                }
                Stage::Revealed => {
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
                }
                Stage::Fragment => {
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
                                    disabled=move || hint_open.get() || hints_left.get() == 0
                                    on:click=move |_| dispatch.run(Msg::OpenHint)
                                >
                                    {move || texts::hint_button(hints_left.get())}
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

            <Viewer photos=photos current=viewer />
        </div>
    }
}

/// Итоговый счёт. Приз — на следующем слайде.
#[component]
fn Finale(
    state: RwSignal<GameState>,
    dispatch: Callback<Msg>,
    content: StoredValue<Content>,
) -> impl IntoView {
    let total = content.with_value(|c| c.cards.len());
    let (guessed, missed) = state.with_untracked(|s| (s.guessed(), s.missed()));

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

            <div class="actions">
                <button type="button" class="btn btn--main" on:click=move |_| dispatch.run(Msg::OpenPrize)>
                    {texts::TO_PRIZE}
                </button>
            </div>
        </div>
    }
}

/// Приз: по сердечку за угаданную фотографию плюс бонусные.
#[component]
fn Prize(state: RwSignal<GameState>, dispatch: Callback<Msg>) -> impl IntoView {
    // Счёт уже не меняется, растут только бонусы.
    let guessed = state.with_untracked(|s| s.guessed());
    let bonus = Memo::new(move |_| state.with(|s| s.bonus));

    view! {
        <div class="screen prize">
            <Emblem />
            <h2 class="title title--small">{texts::PRIZE_TITLE}</h2>
            <p class="prize__line">{move || texts::prize_line(guessed as u32, bonus.get())}</p>
            <div class="hearts">
                {(0..guessed)
                    .map(|_| view! { <span class="heart" inner_html=pixel_svg(sprites::HEART)></span> })
                    .collect_view()}
                <For each=move || 0..bonus.get() key=|i| *i let:_i>
                    <span class="heart heart--bonus" inner_html=pixel_svg(sprites::HEART)></span>
                </For>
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
