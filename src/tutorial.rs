//! Pure std first-run tutorial state machine.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TutorialStep {
    Move,
    AimOrAuto,
    Dash,
    PauseOrSkip,
    Done,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TutorialState {
    pub step: TutorialStep,
    pub step_elapsed: f32,
}

impl TutorialState {
    pub fn new(already_seen: bool) -> Self {
        Self {
            step: if already_seen {
                TutorialStep::Done
            } else {
                TutorialStep::Move
            },
            step_elapsed: 0.0,
        }
    }

    pub fn is_done(self) -> bool {
        self.step == TutorialStep::Done
    }

    pub fn title(self) -> &'static str {
        match self.step {
            TutorialStep::Move => "ШАГ 1/4: ДВИЖЕНИЕ",
            TutorialStep::AimOrAuto => "ШАГ 2/4: СТРЕЛЬБА И АВТОАИМ",
            TutorialStep::Dash => "ШАГ 3/4: РЫВОК И УКЛОНЕНИЕ",
            TutorialStep::PauseOrSkip => "ШАГ 4/4: ПАУЗА И ПРОКАЧКА",
            TutorialStep::Done => "",
        }
    }

    pub fn hint(self) -> &'static str {
        match self.step {
            TutorialStep::Move => {
                "Двигайтесь клавишами WASD или стрелками (F1 — пропустить обучение)"
            }
            TutorialStep::AimOrAuto => "ЛКМ целится вручную, или включите автоаим клавишей F",
            TutorialStep::Dash => "Нажмите ПРОБЕЛ или SHIFT для рывка с неуязвимостью",
            TutorialStep::PauseOrSkip => {
                "ESC/P — пауза и подсказки, клавиши 1–3 или клик — выбор улучшений"
            }
            TutorialStep::Done => "",
        }
    }

    /// Advances the tutorial based on observed player input. Returns true on transition to Done.
    pub fn update(
        &mut self,
        dt: f32,
        moved: bool,
        aimed_or_auto: bool,
        dashed: bool,
        paused: bool,
        skip: bool,
    ) -> bool {
        if self.is_done() {
            return false;
        }
        if skip {
            self.step = TutorialStep::Done;
            self.step_elapsed = 0.0;
            return true;
        }
        self.step_elapsed += dt.max(0.0);
        let next = match self.step {
            TutorialStep::Move if moved || self.step_elapsed >= 6.0 => {
                Some(TutorialStep::AimOrAuto)
            }
            TutorialStep::AimOrAuto if aimed_or_auto || self.step_elapsed >= 6.0 => {
                Some(TutorialStep::Dash)
            }
            TutorialStep::Dash if dashed || self.step_elapsed >= 7.0 => {
                Some(TutorialStep::PauseOrSkip)
            }
            TutorialStep::PauseOrSkip if paused || self.step_elapsed >= 7.0 => {
                Some(TutorialStep::Done)
            }
            _ => None,
        };
        if let Some(next_step) = next {
            self.step = next_step;
            self.step_elapsed = 0.0;
            return next_step == TutorialStep::Done;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tutorial_progresses_through_all_four_steps_and_finishes() {
        let mut tut = TutorialState::new(false);
        assert_eq!(tut.step, TutorialStep::Move);
        assert!(!tut.is_done());

        assert!(!tut.update(0.1, true, false, false, false, false));
        assert_eq!(tut.step, TutorialStep::AimOrAuto);

        assert!(!tut.update(0.1, false, true, false, false, false));
        assert_eq!(tut.step, TutorialStep::Dash);

        assert!(!tut.update(0.1, false, false, true, false, false));
        assert_eq!(tut.step, TutorialStep::PauseOrSkip);

        assert!(tut.update(0.1, false, false, false, true, false));
        assert!(tut.is_done());
    }

    #[test]
    fn tutorial_skip_and_already_seen_start_or_finish_cleanly() {
        let seen = TutorialState::new(true);
        assert!(seen.is_done());

        let mut tut = TutorialState::new(false);
        assert!(tut.update(0.01, false, false, false, false, true));
        assert!(tut.is_done());
    }

    #[test]
    fn tutorial_timeout_advances_step_by_step() {
        let mut tut = TutorialState::new(false);
        tut.update(6.5, false, false, false, false, false);
        assert_eq!(tut.step, TutorialStep::AimOrAuto);
        tut.update(6.5, false, false, false, false, false);
        assert_eq!(tut.step, TutorialStep::Dash);
        tut.update(7.5, false, false, false, false, false);
        assert_eq!(tut.step, TutorialStep::PauseOrSkip);
        assert!(tut.update(7.5, false, false, false, false, false));
        assert!(tut.is_done());
    }

    #[test]
    fn tutorial_done_step_is_terminal() {
        let mut tut = TutorialState::new(true);
        assert!(!tut.update(10.0, true, true, true, true, true));
        assert_eq!(tut.step, TutorialStep::Done);
    }

    #[test]
    fn tutorial_titles_and_hints_are_non_empty_while_active() {
        let mut tut = TutorialState::new(false);
        for _ in 0..4 {
            assert!(!tut.title().is_empty());
            assert!(!tut.hint().is_empty());
            tut.update(10.0, true, true, true, true, false);
        }
        assert!(tut.title().is_empty());
    }

    #[test]
    fn tutorial_negative_dt_does_not_regress_or_panic() {
        let mut tut = TutorialState::new(false);
        assert!(!tut.update(-1.0, false, false, false, false, false));
        assert_eq!(tut.step_elapsed, 0.0);
    }
}
