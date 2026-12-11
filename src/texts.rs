//! Все надписи интерфейса в одном месте, чтобы их было легко поменять.
//! Название игры, подсказки и подписи к фото лежат в `content.toml`.

pub const START: &str = "Начать";
pub const QUESTION: &str = "Что это за место и что за событие?";
pub const HINT: &str = "Подсказка";
pub const REVEAL: &str = "Показать фото";
pub const ASK_RESULT: &str = "Ну что, угадала?";
pub const GUESSED: &str = "Угадала!";
pub const MISSED: &str = "Мимо";

pub const FINALE_TITLE: &str = "Вот и весь наш год!";
pub const PRIZE_TITLE: &str = "А теперь — приз!";
pub const ADD_BONUS: &str = "+ бонусный";
pub const RESTART: &str = "Сыграть ещё раз";
pub const SEASON_AUTO: &str = "авто";

/// Русское склонение по числу: `plural(3, ["поцелуй", "поцелуя", "поцелуев"])`.
pub fn plural(n: u32, forms: [&'static str; 3]) -> &'static str {
    let (tens, ones) = (n % 100 / 10, n % 10);
    if tens == 1 {
        forms[2]
    } else if ones == 1 {
        forms[0]
    } else if (2..=4).contains(&ones) {
        forms[1]
    } else {
        forms[2]
    }
}

pub fn kisses(n: u32) -> String {
    format!("{n} {}", plural(n, ["поцелуй", "поцелуя", "поцелуев"]))
}

pub fn bonus(n: u32) -> String {
    format!("{n} {}", plural(n, ["бонусный", "бонусных", "бонусных"]))
}

/// Фраза под итоговым счётом.
pub fn verdict(guessed: usize, total: usize) -> &'static str {
    if total == 0 {
        return "";
    }
    match guessed * 100 / total {
        100 => "Все до одной! Ты помнишь каждый наш день.",
        75..=99 => "Почти всё угадано — вот это память!",
        40..=74 => "Отличный результат. А остальное — повод вспомнить вместе.",
        1..=39 => "Зато сколько всего мы сейчас вспомнили!",
        _ => "Ничего страшного — главное, что всё это было с нами.",
    }
}

/// Строка с призом на финальном экране.
pub fn prize_line(guessed: u32, bonus_count: u32) -> String {
    if guessed == 0 {
        format!("{} — они положены в любом случае", bonus(bonus_count))
    } else {
        format!("{} за угаданное + {}", kisses(guessed), bonus(bonus_count))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kisses_are_declined_correctly() {
        let cases = [
            (0, "0 поцелуев"),
            (1, "1 поцелуй"),
            (2, "2 поцелуя"),
            (4, "4 поцелуя"),
            (5, "5 поцелуев"),
            (11, "11 поцелуев"),
            (12, "12 поцелуев"),
            (14, "14 поцелуев"),
            (21, "21 поцелуй"),
            (22, "22 поцелуя"),
            (25, "25 поцелуев"),
            (111, "111 поцелуев"),
        ];
        for (n, expected) in cases {
            assert_eq!(kisses(n), expected);
        }
    }

    #[test]
    fn prize_line_mentions_bonus_even_with_zero_guessed() {
        assert_eq!(prize_line(9, 3), "9 поцелуев за угаданное + 3 бонусных");
        assert_eq!(prize_line(1, 1), "1 поцелуй за угаданное + 1 бонусный");
        assert!(prize_line(0, 3).starts_with("3 бонусных"));
    }
}
