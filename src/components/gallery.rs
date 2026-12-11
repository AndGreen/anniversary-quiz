//! Дополнительные фотографии после ответа: лента миниатюр и просмотр
//! на весь экран, где фото можно листать стрелками, свайпом и клавишами.

use crate::texts;
use leptos::{ev, portal::Portal, prelude::*};

/// Свайп короче этого (в пикселях) считается обычным касанием.
const SWIPE_MIN: f64 = 40.0;

/// Лента миниатюр. `photos` — все фотографии карточки для полноэкранного
/// просмотра; в ленте показываются те, что начиная с `first`
/// (главное фото и так видно выше).
#[component]
pub fn Extras(
    photos: StoredValue<Vec<String>>,
    first: usize,
    viewer: RwSignal<Option<usize>>,
) -> impl IntoView {
    let thumbs = photos.with_value(|p| p.iter().cloned().enumerate().skip(first).collect::<Vec<_>>());

    view! {
        <div class="extras">
            <p class="extras__title">{texts::MORE_PHOTOS}</p>
            <ul class="extras__strip">
                {thumbs
                    .into_iter()
                    .map(|(i, src)| {
                        view! {
                            <li>
                                <button
                                    type="button"
                                    class="extras__thumb"
                                    aria-label=format!("{} {}", texts::OPEN_PHOTO, i + 1 - first)
                                    on:click=move |_| viewer.set(Some(i))
                                >
                                    <img src=src alt="" loading="lazy" draggable="false" />
                                </button>
                            </li>
                        }
                    })
                    .collect_view()}
            </ul>
        </div>
    }
}

/// Просмотр на весь экран. Открыт, пока в `current` лежит номер фотографии.
#[component]
pub fn Viewer(photos: StoredValue<Vec<String>>, current: RwSignal<Option<usize>>) -> impl IntoView {
    view! {
        <Show when=move || current.with(Option::is_some)>
            // Вне карточки: у неё и у экранов есть анимации с transform,
            // внутри которых position: fixed перестаёт быть «на весь экран».
            <Portal>
                <ViewerOverlay photos=photos current=current />
            </Portal>
        </Show>
    }
}

#[component]
fn ViewerOverlay(photos: StoredValue<Vec<String>>, current: RwSignal<Option<usize>>) -> impl IntoView {
    let count = photos.with_value(Vec::len);
    let close = move || current.set(None);
    let step = move |delta: isize| {
        current.update(|c| {
            if let Some(i) = c {
                *i = (*i as isize + delta).rem_euclid(count as isize) as usize;
            }
        })
    };

    let keys = window_event_listener(ev::keydown, move |e| match e.key().as_str() {
        "Escape" => close(),
        "ArrowLeft" => step(-1),
        "ArrowRight" => step(1),
        _ => {}
    });
    on_cleanup(move || keys.remove());

    // Фокус на «закрыть», чтобы с клавиатуры сразу можно было выйти.
    let close_btn = NodeRef::<leptos::html::Button>::new();
    Effect::new(move |_| {
        if let Some(btn) = close_btn.get() {
            let _ = btn.focus();
        }
    });

    // Свайп: запоминаем, где палец коснулся, и сравниваем, где отпустил.
    let swipe_from = StoredValue::new(None::<f64>);
    let on_down = move |e: ev::PointerEvent| swipe_from.set_value(Some(e.client_x() as f64));
    let on_up = move |e: ev::PointerEvent| {
        if let Some(from) = swipe_from.try_update_value(Option::take).flatten() {
            let dx = e.client_x() as f64 - from;
            if dx.abs() >= SWIPE_MIN && count > 1 {
                step(if dx < 0.0 { 1 } else { -1 });
            }
        }
    };

    let src = move || current.get().and_then(|i| photos.with_value(|p| p.get(i).cloned()));

    view! {
        <div
            class="viewer"
            role="dialog"
            aria-modal="true"
            aria-label=texts::VIEWER
            on:pointerdown=on_down
            on:pointerup=on_up
            on:pointercancel=move |_| swipe_from.set_value(None)
        >
            <img class="viewer__img" src=src alt="" draggable="false" />
            <button
                type="button"
                class="viewer__btn viewer__close"
                aria-label=texts::CLOSE
                node_ref=close_btn
                on:click=move |_| close()
            >
                "✕"
            </button>
            {(count > 1)
                .then(|| {
                    view! {
                        <button
                            type="button"
                            class="viewer__btn viewer__nav viewer__nav--prev"
                            aria-label=texts::PREV_PHOTO
                            on:click=move |_| step(-1)
                        >
                            "‹"
                        </button>
                        <button
                            type="button"
                            class="viewer__btn viewer__nav viewer__nav--next"
                            aria-label=texts::NEXT_PHOTO
                            on:click=move |_| step(1)
                        >
                            "›"
                        </button>
                        <p class="viewer__count">
                            {move || format!("{} / {count}", current.get().unwrap_or(0) + 1)}
                        </p>
                    }
                })}
        </div>
    }
}
