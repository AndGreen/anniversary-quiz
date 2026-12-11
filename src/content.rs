//! Карточки игры. Всё содержимое лежит в `content.toml` в корне проекта
//! и вшивается в программу при сборке.

use crate::season::Season;
use serde::Deserialize;

const MONTHS: [&str; 12] = [
    "Январь",
    "Февраль",
    "Март",
    "Апрель",
    "Май",
    "Июнь",
    "Июль",
    "Август",
    "Сентябрь",
    "Октябрь",
    "Ноябрь",
    "Декабрь",
];

/// Положение фотографии, показанной целиком (см. `.photo__img` в CSS).
pub const FULL_TRANSFORM: &str = "scale(1) translate(-50%, -50%)";

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Card {
    /// Месяц фотографии, 1–12. От него зависит сезон оформления.
    pub month: u8,
    /// Путь к картинке относительно страницы, например `photos/01.jpg`.
    pub image: String,
    /// Центр кусочка: проценты от ширины и высоты фотографии.
    pub focus: [f32; 2],
    /// Во сколько раз кусочек увеличен относительно целой фотографии.
    pub zoom: f32,
    pub hint: String,
    /// Подпись после раскрытия: место и событие.
    pub answer: String,
    /// Дополнительные фотографии этого месяца: показываются после ответа,
    /// просто чтобы посмотреть и вспомнить. Можно не указывать.
    #[serde(default)]
    pub extras: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Content {
    pub title: String,
    pub subtitle: String,
    pub cards: Vec<Card>,
}

impl Content {
    pub fn load() -> Content {
        Content::parse(include_str!("../content.toml")).expect("content.toml: ошибка в файле")
    }

    pub fn parse(source: &str) -> Result<Content, String> {
        let content: Content = toml::from_str(source).map_err(|e| e.to_string())?;
        for (i, card) in content.cards.iter().enumerate() {
            card.validate()
                .map_err(|e| format!("карточка №{}: {e}", i + 1))?;
        }
        Ok(content)
    }
}

impl Card {
    fn validate(&self) -> Result<(), String> {
        if !(1..=12).contains(&self.month) {
            return Err(format!("month = {} (нужно от 1 до 12)", self.month));
        }
        if self.zoom < 1.0 {
            return Err(format!("zoom = {} (нужно 1 или больше)", self.zoom));
        }
        if self.focus.iter().any(|v| !(0.0..=100.0).contains(v)) {
            return Err(format!("focus = {:?} (нужны проценты 0–100)", self.focus));
        }
        Ok(())
    }

    pub fn season(&self) -> Season {
        Season::from_month(self.month)
    }

    pub fn month_name(&self) -> &'static str {
        MONTHS[(self.month as usize - 1) % 12]
    }

    /// CSS-трансформация, при которой в рамке виден только кусочек.
    ///
    /// Картинка стоит левым верхним углом в центре рамки. Сдвиг на
    /// `-focus` процентов её собственного размера приводит нужную точку
    /// в центр, а `scale` увеличивает вокруг этой точки. Поэтому не нужно
    /// знать ни размер, ни пропорции фотографии.
    pub fn fragment_transform(&self) -> String {
        // Не даём кусочку вылезти за край фотографии.
        let half = 50.0 / self.zoom;
        let x = self.focus[0].clamp(half, 100.0 - half);
        let y = self.focus[1].clamp(half, 100.0 - half);
        format!("scale({}) translate(-{x:.2}%, -{y:.2}%)", self.zoom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_content_is_valid() {
        let content = Content::load();
        assert!(!content.cards.is_empty());
        assert!(!content.title.is_empty());
    }

    #[test]
    fn bundled_content_has_one_card_per_month() {
        let content = Content::load();
        let mut months: Vec<u8> = content.cards.iter().map(|c| c.month).collect();
        months.sort_unstable();
        assert_eq!(months, (1..=12).collect::<Vec<u8>>());
    }

    #[test]
    fn extras_are_optional() {
        let source = r#"
            title = "t"
            subtitle = "s"
            [[cards]]
            month = 1
            image = "a.jpg"
            focus = [50, 50]
            zoom = 4
            hint = "h"
            answer = "a"
            [[cards]]
            month = 2
            image = "b.jpg"
            focus = [50, 50]
            zoom = 4
            hint = "h"
            answer = "a"
            extras = ["b-1.jpg", "b-2.jpg"]
        "#;
        let content = Content::parse(source).unwrap();
        assert!(content.cards[0].extras.is_empty());
        assert_eq!(content.cards[1].extras, ["b-1.jpg", "b-2.jpg"]);
    }

    #[test]
    fn bad_values_are_rejected_with_card_number() {
        let source = r#"
            title = "t"
            subtitle = "s"
            [[cards]]
            month = 13
            image = "a.jpg"
            focus = [50, 50]
            zoom = 4
            hint = "h"
            answer = "a"
        "#;
        let err = Content::parse(source).unwrap_err();
        assert!(err.contains("карточка №1"), "{err}");
    }

    fn card(focus: [f32; 2], zoom: f32) -> Card {
        Card {
            month: 1,
            image: String::new(),
            focus,
            zoom,
            hint: String::new(),
            answer: String::new(),
            extras: Vec::new(),
        }
    }

    #[test]
    fn fragment_is_centered_on_focus() {
        assert_eq!(
            card([30.0, 60.0], 4.0).fragment_transform(),
            "scale(4) translate(-30.00%, -60.00%)"
        );
    }

    #[test]
    fn fragment_never_leaves_the_photo() {
        // При увеличении ×5 виден участок в 20 % ширины, значит центр
        // не может быть ближе 10 % к краю.
        assert_eq!(
            card([0.0, 100.0], 5.0).fragment_transform(),
            "scale(5) translate(-10.00%, -90.00%)"
        );
    }
}
