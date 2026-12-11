use anniversary_quiz::{browser, content::Content, App};
use leptos::prelude::*;

fn main() {
    console_error_panic_hook::set_once();
    let total = Content::load().cards.len();
    let saved = browser::load(total).unwrap_or_default();
    leptos::mount::mount_to_body(move || view! { <App initial=saved.clone() /> });
}
