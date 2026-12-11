//! Вся логика игры. Здесь нет ни браузера, ни Leptos:
//! состояние меняется только через [`GameState::apply`], поэтому
//! правила проверяются обычным `cargo test`.

use crate::season::Season;
use serde::{Deserialize, Serialize};

/// Сколько бонусных поцелуйчиков положено «в любом случае».
pub const STARTING_BONUS: u32 = 3;

/// Сколько подсказок можно открыть за всю игру.
pub const HINT_LIMIT: u32 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Stage {
    /// Виден только кусочек фотографии.
    Fragment,
    /// Фотография показана целиком, ждём ответа «угадала / мимо».
    Revealed,
    /// Ответ записан, показываем дополнительные фотографии
    /// и ждём кнопки «следующий вопрос».
    Answered,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Phase {
    Intro,
    Round { index: usize, stage: Stage },
    /// Итоговый счёт.
    Finale,
    /// Отдельный слайд с призом, сюда ведёт кнопка из финала.
    Prize,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct GameState {
    pub phase: Phase,
    /// Ответы по уже сыгранным карточкам: `true` — угадано.
    pub results: Vec<bool>,
    pub hint_open: bool,
    /// Сколько подсказок уже открыто за игру (не больше [`HINT_LIMIT`]).
    /// `default` — чтобы старые сохранения без этого поля тоже загружались.
    #[serde(default)]
    pub hints_used: u32,
    pub bonus: u32,
    /// `None` — сезон выбирается автоматически по месяцу карточки.
    pub season_override: Option<Season>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Msg {
    Start,
    OpenHint,
    Reveal,
    Answer(bool),
    Next,
    OpenPrize,
    AddBonus,
    Restart,
    SetSeason(Option<Season>),
}

impl Default for GameState {
    fn default() -> Self {
        GameState {
            phase: Phase::Intro,
            results: Vec::new(),
            hint_open: false,
            hints_used: 0,
            bonus: STARTING_BONUS,
            season_override: None,
        }
    }
}

impl GameState {
    /// Единственное место, где меняется состояние.
    /// `total` — количество карточек в игре.
    /// Сообщения, не подходящие к текущей фазе, игнорируются.
    pub fn apply(&mut self, msg: Msg, total: usize) {
        match (msg, self.phase) {
            (Msg::Start, Phase::Intro) => {
                self.phase = if total == 0 {
                    Phase::Finale
                } else {
                    Phase::Round {
                        index: 0,
                        stage: Stage::Fragment,
                    }
                };
            }
            (
                Msg::OpenHint,
                Phase::Round {
                    stage: Stage::Fragment,
                    ..
                },
            ) if !self.hint_open && self.hints_left() > 0 => {
                self.hint_open = true;
                self.hints_used += 1;
            }
            (
                Msg::Reveal,
                Phase::Round {
                    index,
                    stage: Stage::Fragment,
                },
            ) => {
                self.phase = Phase::Round {
                    index,
                    stage: Stage::Revealed,
                };
            }
            (
                Msg::Answer(guessed),
                Phase::Round {
                    index,
                    stage: Stage::Revealed,
                },
            ) => {
                self.results.push(guessed);
                self.phase = Phase::Round {
                    index,
                    stage: Stage::Answered,
                };
            }
            (
                Msg::Next,
                Phase::Round {
                    index,
                    stage: Stage::Answered,
                },
            ) => {
                self.hint_open = false;
                let next = index + 1;
                self.phase = if next < total {
                    Phase::Round {
                        index: next,
                        stage: Stage::Fragment,
                    }
                } else {
                    Phase::Finale
                };
            }
            (Msg::OpenPrize, Phase::Finale) => self.phase = Phase::Prize,
            (Msg::AddBonus, Phase::Prize) => self.bonus += 1,
            (Msg::Restart, _) => {
                *self = GameState {
                    season_override: self.season_override,
                    ..GameState::default()
                };
            }
            (Msg::SetSeason(season), _) => self.season_override = season,
            _ => {}
        }
    }

    /// Сколько подсказок ещё можно открыть.
    pub fn hints_left(&self) -> u32 {
        HINT_LIMIT.saturating_sub(self.hints_used)
    }

    pub fn guessed(&self) -> usize {
        self.results.iter().filter(|&&r| r).count()
    }

    pub fn missed(&self) -> usize {
        self.results.len() - self.guessed()
    }

    /// Итоговый приз: по поцелуйчику за каждую угаданную карточку плюс бонусные.
    pub fn kisses(&self) -> u32 {
        self.guessed() as u32 + self.bonus
    }

    /// Подходит ли сохранённое состояние к игре из `total` карточек.
    /// Нужно при загрузке из localStorage: набор карточек мог измениться.
    pub fn fits(&self, total: usize) -> bool {
        if self.hints_used > HINT_LIMIT {
            return false;
        }
        match self.phase {
            Phase::Intro => self.results.is_empty(),
            Phase::Round { index, stage } => {
                let answered = usize::from(stage == Stage::Answered);
                index < total && self.results.len() == index + answered
            }
            Phase::Finale | Phase::Prize => self.results.len() == total,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOTAL: usize = 12;

    fn play(answers: &[bool]) -> GameState {
        let mut s = GameState::default();
        s.apply(Msg::Start, TOTAL);
        for &a in answers {
            s.apply(Msg::Reveal, TOTAL);
            s.apply(Msg::Answer(a), TOTAL);
            s.apply(Msg::Next, TOTAL);
        }
        s
    }

    #[test]
    fn starts_on_intro_with_zero_score() {
        let s = GameState::default();
        assert_eq!(s.phase, Phase::Intro);
        assert_eq!((s.guessed(), s.missed()), (0, 0));
    }

    #[test]
    fn score_counts_guessed_and_missed() {
        let s = play(&[true, true, false]);
        assert_eq!((s.guessed(), s.missed()), (2, 1));
        assert_eq!(
            s.phase,
            Phase::Round {
                index: 3,
                stage: Stage::Fragment
            }
        );
    }

    #[test]
    fn cannot_answer_before_reveal() {
        let mut s = GameState::default();
        s.apply(Msg::Start, TOTAL);
        s.apply(Msg::Answer(true), TOTAL);
        assert!(s.results.is_empty());
        assert_eq!(
            s.phase,
            Phase::Round {
                index: 0,
                stage: Stage::Fragment
            }
        );
    }

    #[test]
    fn hint_opens_on_demand_and_closes_for_next_card() {
        let mut s = GameState::default();
        s.apply(Msg::Start, TOTAL);
        assert!(!s.hint_open);
        s.apply(Msg::OpenHint, TOTAL);
        assert!(s.hint_open);
        s.apply(Msg::Reveal, TOTAL);
        s.apply(Msg::Answer(false), TOTAL);
        s.apply(Msg::Next, TOTAL);
        assert!(!s.hint_open);
    }

    #[test]
    fn only_three_hints_per_game() {
        let mut s = GameState::default();
        s.apply(Msg::Start, TOTAL);
        assert_eq!(s.hints_left(), HINT_LIMIT);
        for card in 0..5 {
            s.apply(Msg::OpenHint, TOTAL);
            s.apply(Msg::OpenHint, TOTAL);
            let expected = card < HINT_LIMIT as usize;
            assert_eq!(s.hint_open, expected, "карточка {card}");
            s.apply(Msg::Reveal, TOTAL);
            s.apply(Msg::Answer(true), TOTAL);
            s.apply(Msg::Next, TOTAL);
        }
        assert_eq!(s.hints_used, HINT_LIMIT, "повторное нажатие не тратит подсказку");
        assert_eq!(s.hints_left(), 0);
    }

    #[test]
    fn hint_cannot_be_opened_after_reveal() {
        let mut s = GameState::default();
        s.apply(Msg::Start, TOTAL);
        s.apply(Msg::Reveal, TOTAL);
        s.apply(Msg::OpenHint, TOTAL);
        assert!(!s.hint_open);
        assert_eq!(s.hints_used, 0);
    }

    #[test]
    fn restart_returns_all_hints() {
        let mut s = GameState::default();
        s.apply(Msg::Start, TOTAL);
        s.apply(Msg::OpenHint, TOTAL);
        s.apply(Msg::Restart, TOTAL);
        assert_eq!(s.hints_left(), HINT_LIMIT);
    }

    #[test]
    fn old_save_without_hint_counter_still_loads() {
        let mut v = serde_json::to_value(play(&[true])).unwrap();
        v.as_object_mut().unwrap().remove("hints_used");
        let s: GameState = serde_json::from_value(v).unwrap();
        assert_eq!(s.hints_used, 0);
        assert!(s.fits(TOTAL));
    }

    #[test]
    fn answer_shows_extra_photos_until_next_is_pressed() {
        let mut s = GameState::default();
        s.apply(Msg::Start, TOTAL);
        s.apply(Msg::Next, TOTAL);
        assert_eq!(
            s.phase,
            Phase::Round {
                index: 0,
                stage: Stage::Fragment
            },
            "пропустить вопрос нельзя"
        );
        s.apply(Msg::Reveal, TOTAL);
        s.apply(Msg::Answer(true), TOTAL);
        assert_eq!(
            s.phase,
            Phase::Round {
                index: 0,
                stage: Stage::Answered
            }
        );
        assert_eq!(s.guessed(), 1, "счёт обновляется сразу после ответа");
        assert!(s.fits(TOTAL));
        s.apply(Msg::Answer(false), TOTAL);
        assert_eq!(s.results.len(), 1, "ответить дважды нельзя");
        s.apply(Msg::Next, TOTAL);
        assert_eq!(
            s.phase,
            Phase::Round {
                index: 1,
                stage: Stage::Fragment
            }
        );
    }

    #[test]
    fn last_answer_leads_to_finale() {
        let s = play(&[true; TOTAL]);
        assert_eq!(s.phase, Phase::Finale);
        assert_eq!((s.guessed(), s.missed()), (TOTAL, 0));
    }

    #[test]
    fn prize_opens_only_from_finale() {
        let mut s = play(&[true, false]);
        s.apply(Msg::OpenPrize, TOTAL);
        assert!(matches!(s.phase, Phase::Round { .. }), "посреди игры приз не открыть");

        let mut s = play(&[true; TOTAL]);
        s.apply(Msg::OpenPrize, TOTAL);
        assert_eq!(s.phase, Phase::Prize);
        assert!(s.fits(TOTAL));
    }

    #[test]
    fn prize_is_guessed_plus_bonus_and_bonus_grows_only_on_prize_slide() {
        let mut s = play(&[true, false, true]);
        s.apply(Msg::AddBonus, TOTAL);
        assert_eq!(s.bonus, STARTING_BONUS, "до финала бонус не растёт");

        let mut s = play(&[
            true, false, true, true, false, true, true, true, false, true, true, true,
        ]);
        assert_eq!(s.kisses(), 9 + STARTING_BONUS);
        s.apply(Msg::AddBonus, TOTAL);
        assert_eq!(s.bonus, STARTING_BONUS, "на слайде со счётом бонус не растёт");
        s.apply(Msg::OpenPrize, TOTAL);
        s.apply(Msg::AddBonus, TOTAL);
        s.apply(Msg::AddBonus, TOTAL);
        assert_eq!(s.kisses(), 9 + STARTING_BONUS + 2);
    }

    #[test]
    fn even_zero_guessed_gets_bonus_kisses() {
        let s = play(&[false; TOTAL]);
        assert_eq!(s.guessed(), 0);
        assert!(s.kisses() > 0);
    }

    #[test]
    fn restart_resets_game_but_keeps_season_choice() {
        let mut s = play(&[true; TOTAL]);
        s.apply(Msg::SetSeason(Some(Season::Autumn)), TOTAL);
        s.apply(Msg::OpenPrize, TOTAL);
        s.apply(Msg::AddBonus, TOTAL);
        s.apply(Msg::Restart, TOTAL);
        assert_eq!(s.phase, Phase::Intro);
        assert!(s.results.is_empty());
        assert_eq!(s.bonus, STARTING_BONUS);
        assert_eq!(s.season_override, Some(Season::Autumn));
    }

    #[test]
    fn season_can_be_switched_any_time_and_returned_to_auto() {
        let mut s = GameState::default();
        s.apply(Msg::SetSeason(Some(Season::Summer)), TOTAL);
        assert_eq!(s.season_override, Some(Season::Summer));
        s.apply(Msg::Start, TOTAL);
        s.apply(Msg::SetSeason(None), TOTAL);
        assert_eq!(s.season_override, None);
    }

    #[test]
    fn saved_state_is_checked_against_card_count() {
        assert!(GameState::default().fits(TOTAL));
        assert!(play(&[true, false]).fits(TOTAL));
        let mut answered = play(&[true, false]);
        answered.apply(Msg::Reveal, TOTAL);
        answered.apply(Msg::Answer(true), TOTAL);
        assert!(answered.fits(TOTAL));
        assert!(play(&[true; TOTAL]).fits(TOTAL));
        // Сохранили на 12 карточках, а в игре осталось 5.
        assert!(!play(&[true; 8]).fits(5));
        assert!(!play(&[true; TOTAL]).fits(5));
    }

    #[test]
    fn state_survives_json_roundtrip() {
        let s = play(&[true, false, true]);
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(serde_json::from_str::<GameState>(&json).unwrap(), s);
    }
}
