//! Рамка с фотографией: сначала виден кусочек, потом фото «отъезжает» целиком.

use crate::content::FULL_TRANSFORM;
use leptos::prelude::*;

/// Файл фотографии не нарезается: кусочек — это та же картинка,
/// увеличенная и сдвинутая через `transform`. Переход к целой фотографии
/// анимирует CSS (см. `.photo__img`).
#[component]
pub fn Photo(
    src: String,
    /// Трансформация для кусочка, см. `Card::fragment_transform`.
    fragment: String,
    #[prop(into)] revealed: Signal<bool>,
    /// Нажатие на раскрытую фотографию (открывает её на весь экран).
    /// Пока виден только кусочек, нажатие ничего не делает.
    #[prop(optional)]
    on_open: Option<Callback<()>>,
) -> impl IntoView {
    let transform = move || {
        if revealed.get() {
            FULL_TRANSFORM.to_string()
        } else {
            fragment.clone()
        }
    };

    view! {
        <figure
            class="photo pixel-box"
            class:is-revealed=move || revealed.get()
            class:is-zoomable=move || revealed.get() && on_open.is_some()
            on:click=move |_| {
                if let Some(open) = on_open.filter(|_| revealed.get_untracked()) {
                    open.run(());
                }
            }
        >
            <div class="photo__frame">
                <img class="photo__img" src=src alt="" draggable="false" style:transform=transform />
            </div>
        </figure>
    }
}
