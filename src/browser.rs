//! Всё, что зависит от браузера: сохранение прогресса и текущая дата.
//! Вне браузера (тесты, examples/snapshot.rs) функции ничего не делают.

use crate::model::GameState;

#[cfg(feature = "csr")]
const STORAGE_KEY: &str = "anniversary-quiz/state/v1";

/// Сохранённая игра, если она есть и подходит к текущему набору карточек.
/// Адрес с `#reset` на конце начинает игру заново.
#[cfg(feature = "csr")]
pub fn load(total: usize) -> Option<GameState> {
    let window = web_sys::window()?;
    let storage = window.local_storage().ok()??;
    if window.location().hash().ok().as_deref() == Some("#reset") {
        let _ = storage.remove_item(STORAGE_KEY);
        return None;
    }
    let json = storage.get_item(STORAGE_KEY).ok()??;
    let state: GameState = serde_json::from_str(&json).ok()?;
    state.fits(total).then_some(state)
}

#[cfg(feature = "csr")]
pub fn save(state: &GameState) {
    let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) else {
        return;
    };
    if let Ok(json) = serde_json::to_string(state) {
        // В приватном режиме запись может быть запрещена — это не страшно.
        let _ = storage.set_item(STORAGE_KEY, &json);
    }
}

/// Текущий месяц (1–12) по часам устройства.
#[cfg(feature = "csr")]
pub fn current_month() -> Option<u8> {
    Some(js_sys::Date::new_0().get_month() as u8 + 1)
}

#[cfg(not(feature = "csr"))]
pub fn load(_total: usize) -> Option<GameState> {
    None
}

#[cfg(not(feature = "csr"))]
pub fn save(_state: &GameState) {}

#[cfg(not(feature = "csr"))]
pub fn current_month() -> Option<u8> {
    None
}
