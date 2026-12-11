//! Рендерит экраны игры в статичные HTML-файлы, без браузера и wasm.
//! Удобно, чтобы посмотреть оформление всех сезонов и экранов разом,
//! не прокликивая игру:
//!
//! ```text
//! cargo run --example snapshot --no-default-features --features ssr
//! ```
//!
//! Результат — папка `target/snapshot`, открывать `index.html`.
//! Кнопки на этих страницах не работают: это только картинка.

use anniversary_quiz::model::{GameState, Msg};
use anniversary_quiz::season::Season;
use anniversary_quiz::{content::Content, App};
use leptos::prelude::*;
use std::{fs, io, path::Path};

fn main() -> io::Result<()> {
    let total = Content::load().cards.len();
    let out = Path::new("target/snapshot");
    fs::create_dir_all(out)?;
    fs::copy("styles/main.css", out.join("main.css"))?;
    copy_dir(Path::new("assets/photos"), &out.join("photos"))?;
    copy_dir(Path::new("assets/fonts"), &out.join("fonts"))?;

    let mut pages: Vec<(String, GameState)> = Vec::new();

    for season in Season::ALL {
        let mut s = GameState::default();
        s.apply(Msg::SetSeason(Some(season)), total);
        pages.push((format!("intro-{}", season.slug()), s));
    }

    // Раунд: кусочек, кусочек с подсказкой, раскрытое фото.
    let mut s = play(&[true, true, false], total);
    pages.push(("round-fragment".into(), s.clone()));
    s.apply(Msg::OpenHint, total);
    pages.push(("round-hint".into(), s.clone()));
    s.apply(Msg::Reveal, total);
    pages.push(("round-revealed".into(), s.clone()));
    s.apply(Msg::Answer(true), total);
    pages.push(("round-answered".into(), s));

    let summer = play(&[true, false, true, true, true, false], total);
    pages.push(("round-summer".into(), summer));
    let autumn = play(
        &[true, false, true, true, true, false, true, true, true],
        total,
    );
    pages.push(("round-autumn".into(), autumn));

    let mut answers = vec![true; total];
    for i in [1, 5, 8] {
        if let Some(a) = answers.get_mut(i) {
            *a = false;
        }
    }
    let mut finale = play(&answers, total);
    pages.push(("finale".into(), finale.clone()));
    finale.apply(Msg::OpenPrize, total);
    pages.push(("prize".into(), finale));

    let mut index =
        String::from("<!DOCTYPE html><meta charset=\"utf-8\"><title>Снимки</title><ul>");
    for (name, state) in pages {
        let body = Owner::new().with(|| view! { <App initial=state /> }.to_html());
        let page = format!(
            "<!DOCTYPE html><html lang=\"ru\"><head><meta charset=\"utf-8\">\
             <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
             <title>{name}</title><link rel=\"stylesheet\" href=\"main.css\"></head>\
             <body>{body}</body></html>"
        );
        fs::write(out.join(format!("{name}.html")), page)?;
        index.push_str(&format!("<li><a href=\"{name}.html\">{name}</a></li>"));
    }
    index.push_str("</ul>");
    fs::write(out.join("index.html"), index)?;

    println!("Готово: {}", out.join("index.html").display());
    Ok(())
}

/// Состояние после ответов `answers` на первые карточки.
fn play(answers: &[bool], total: usize) -> GameState {
    let mut s = GameState::default();
    s.apply(Msg::Start, total);
    for &a in answers {
        s.apply(Msg::Reveal, total);
        s.apply(Msg::Answer(a), total);
        s.apply(Msg::Next, total);
    }
    s
}

fn copy_dir(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            fs::copy(entry.path(), to.join(entry.file_name()))?;
        }
    }
    Ok(())
}
