//! Все надписи интерфейса в одном месте, чтобы их было легко поменять.
//! Название игры, подсказки и подписи к фото лежат в `content.toml`.

pub const START: &str = "Начать";
pub const QUESTION: &str = "Что это за место и что за событие?";
pub const HINT: &str = "Подсказка";
pub const HINTS: &str = "Подсказки";
pub const REVEAL: &str = "Показать фото";
pub const ASK_RESULT: &str = "Ну что, угадала?";
pub const GUESSED: &str = "Угадала!";
pub const MISSED: &str = "Мимо";
pub const MORE_PHOTOS: &str = "Ещё фотки этого месяца";
pub const NEXT_QUESTION: &str = "Следующий вопрос";
pub const TO_RESULTS: &str = "К итогам";

pub const VIEWER: &str = "Фото на весь экран";
pub const OPEN_PHOTO: &str = "Открыть фото";
pub const CLOSE: &str = "Закрыть";
pub const PREV_PHOTO: &str = "Предыдущее фото";
pub const NEXT_PHOTO: &str = "Следующее фото";

pub const FINALE_TITLE: &str = "Вот и весь наш годик!";
pub const TO_PRIZE: &str = "Перейти к призу";
pub const PRIZE_TITLE: &str = "А теперь — приз!";
pub const ADD_BONUS: &str = "+ бонусный";
pub const RESTART: &str = "Сыграть ещё раз";
pub const SEASON_AUTO: &str = "авто";

/// Русское склонение по числу: `plural(3, ["поцелуйчик", "поцелуйчика", "поцелуйчиков"])`.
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

const KISS_FORMS: [&str; 3] = ["поцелуйчик", "поцелуйчика", "поцелуйчиков"];

pub fn kisses(n: u32) -> String {
    format!("{n} {}", plural(n, KISS_FORMS))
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

/// Надпись на кнопке подсказки. Сколько осталось, видно в счётчике вверху.
pub fn hint_button(left: u32) -> &'static str {
    if left == 0 {
        "Подсказок больше нет"
    } else {
        HINT
    }
}

/// Подпись для экранного диктора к счётчику подсказок вверху.
pub fn hints_left_label(left: u32) -> String {
    format!("Осталось подсказок: {left}")
}

/// Строка с призом на слайде приза.
pub fn prize_line(guessed: u32, bonus_count: u32) -> String {
    if guessed == 0 {
        format!(
            "{} {} — они положены в любом случае",
            bonus(bonus_count),
            plural(bonus_count, KISS_FORMS)
        )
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
            (0, "0 поцелуйчиков"),
            (1, "1 поцелуйчик"),
            (2, "2 поцелуйчика"),
            (4, "4 поцелуйчика"),
            (5, "5 поцелуйчиков"),
            (11, "11 поцелуйчиков"),
            (12, "12 поцелуйчиков"),
            (14, "14 поцелуйчиков"),
            (21, "21 поцелуйчик"),
            (22, "22 поцелуйчика"),
            (25, "25 поцелуйчиков"),
            (111, "111 поцелуйчиков"),
        ];
        for (n, expected) in cases {
            assert_eq!(kisses(n), expected);
        }
    }

    #[test]
    fn prize_line_mentions_bonus_even_with_zero_guessed() {
        assert_eq!(prize_line(9, 3), "9 поцелуйчиков за угаданное + 3 бонусных");
        assert_eq!(prize_line(1, 1), "1 поцелуйчик за угаданное + 1 бонусный");
        assert_eq!(
            prize_line(0, 3),
            "3 бонусных поцелуйчика — они положены в любом случае"
        );
        assert_eq!(
            prize_line(0, 5),
            "5 бонусных поцелуйчиков — они положены в любом случае"
        );
        assert_eq!(
            prize_line(0, 1),
            "1 бонусный поцелуйчик — они положены в любом случае"
        );
    }
}
