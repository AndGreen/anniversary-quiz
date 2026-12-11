//! Экран состоит из двух независимых слоёв:
//! сцена ([`Scene`]) на фоне и игра ([`TopBar`], [`GameCard`]) поверх неё.

mod gallery;
mod game_card;
mod photo;
mod scene;
mod top_bar;

pub use gallery::{Extras, Viewer};
pub use game_card::GameCard;
pub use photo::Photo;
pub use scene::Scene;
pub use top_bar::{SeasonSwitch, TopBar};
