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
) -> impl IntoView {
    let transform = move || {
        if revealed.get() {
            FULL_TRANSFORM.to_string()
        } else {
            fragment.clone()
        }
    };

    view! {
        <figure class="photo pixel-box" class:is-revealed=move || revealed.get()>
            <div class="photo__frame">
                <img class="photo__img" src=src alt="" draggable="false" style:transform=transform />
            </div>
        </figure>
    }
}
