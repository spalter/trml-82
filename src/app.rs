use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::time::Instant;
use strum::IntoEnumIterator;

use crate::language::Language;

/// Identifies which menu component the user cursor currently targets.
#[derive(PartialEq)]
pub enum MenuSelection {
    Duration,
    Language,
    Start,
}

/// Represents the top level state map for the `App` UI flow.
pub enum AppState {
    Menu,
    Typing,
    Results,
}

/// Tracks the core variables, timings, statistics, and state variables for TRML.
pub struct App {
    pub state: AppState,
    pub words: Vec<String>,
    pub target_text: String,
    pub typed_text: String,
    pub cursor_pos: usize,
    pub session_duration: u64,
    pub start_time: Option<Instant>,
    pub wpm: f64,
    pub accuracy: f64,
    pub errors: usize,
    pub selected_language: Language,
    pub custom_file: Option<String>,
    pub menu_selection: MenuSelection,
    pub needs_redraw: bool,
    pub last_elapsed_secs: u64,
}

impl App {
    /// Create a new `App` typing test instance.
    /// 
    /// Initializes to the `Menu` state by default and setups base metrics.
    /// 
    /// # Arguments
    /// 
    /// * `duration` - Maximum number of seconds the test lasts
    /// * `file` - Optional path parameter loading words from an external file
    /// * `initial_words` - Words block array to initialize as a pool
    /// 
    /// # Returns
    /// 
    /// An `App` constructed instance
    pub fn new(duration: u64, file: Option<String>, initial_words: Vec<String>) -> Self {
        let target_text = initial_words.join(" ");

        Self {
            state: AppState::Menu,
            words: initial_words,
            target_text,
            typed_text: String::new(),
            cursor_pos: 0,
            session_duration: duration,
            start_time: None,
            wpm: 0.0,
            accuracy: 0.0,
            errors: 0,
            selected_language: Language::English,
            custom_file: file,
            menu_selection: MenuSelection::Duration,
            needs_redraw: true,
            last_elapsed_secs: 0,
        }
    }

    /// Shuffles the active words list creating a batch of words up to a limit
    /// and resets typing metrics so the user can start from a blank slate.
    pub fn randomize_text(&mut self) {
        use rand::seq::SliceRandom;
        let mut rng = rand::rng();
        self.words.shuffle(&mut rng);
        self.target_text = self
            .words
            .iter()
            .take(100)
            .cloned()
            .collect::<Vec<_>>()
            .join(self.selected_language.word_separator());
        self.typed_text.clear();
        self.cursor_pos = 0;
        self.errors = 0;
        self.start_time = None;
        self.last_elapsed_secs = 0;
        self.needs_redraw = true;
    }

    /// Triggers the actual typing test UI.
    ///
    /// It transitions state immediately and seeds `self.target_text`.
    pub fn start_typing(&mut self) {
        self.randomize_text();
        self.state = AppState::Typing;
    }

    /// Terminates the current loop of the typing session.
    /// 
    /// Re-evaluates final stats and moves to `Results` menu variant.
    pub fn end_session(&mut self) {
        self.state = AppState::Results;
        self.calculate_stats();
        self.needs_redraw = true;
    }

    /// Evaluates speed and precision over text buffers using an algebraic formula hook.
    ///
    /// Uses standard metrics logic: Accuracy percentage = (Total Character Match Rate / Number of Typed Chars) * 100
    /// Words Per Minute = ((Correct Character Entries / 5.0) / Calculated Minute Float duration elapsed)
    pub fn calculate_stats(&mut self) {
        let elapsed = self
            .start_time
            .map(|t| t.elapsed().as_secs_f64())
            .unwrap_or(0.1)
            .max(0.1);
        let minutes = elapsed / 60.0;

        let mut correct_chars = 0;
        let mut errors = 0;

        for (typed_c, target_c) in self.typed_text.chars().zip(self.target_text.chars()) {
            if typed_c == target_c {
                correct_chars += 1;
            } else {
                errors += 1;
            }
        }

        self.errors = errors;
        self.wpm = (correct_chars as f64 / 5.0) / minutes;

        let total_typed = self.typed_text.chars().count();
        self.accuracy = if total_typed > 0 {
            (correct_chars as f64 / total_typed as f64) * 100.0
        } else {
            0.0
        };
    }

    /// Intercepts valid terminal `KeyEvent` inputs mutating memory matching the `AppState`.
    /// 
    /// Determines logic paths for updating menu parameters (duration lengths, selected language)
    /// vs. entering buffer keys during the `Typing` state.
    /// 
    /// # Arguments
    /// 
    /// * `key` - Crossterm matched input key press 
    /// 
    /// # Returns
    /// 
    /// * `bool` value designating if you should Break/Quit/Esc out of the session.
    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        self.needs_redraw = true;

        match key.code {
            KeyCode::Esc => return true,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => return true,
            _ => {}
        }

        match self.state {
            AppState::Menu => {
                match key.code {
                    KeyCode::Enter => {
                        if self.menu_selection == MenuSelection::Start {
                            self.start_typing()
                        } else {
                            // Convenience shortcut
                            self.start_typing()
                        }
                    }
                    KeyCode::Up => {
                        self.menu_selection = match self.menu_selection {
                            MenuSelection::Duration => MenuSelection::Start, // Wrap around
                            MenuSelection::Language => MenuSelection::Duration,
                            MenuSelection::Start => MenuSelection::Language,
                        };
                    }
                    KeyCode::Down => {
                        self.menu_selection = match self.menu_selection {
                            MenuSelection::Duration => MenuSelection::Language,
                            MenuSelection::Language => MenuSelection::Start,
                            MenuSelection::Start => MenuSelection::Duration, // Wrap around
                        };
                    }
                    KeyCode::Left => {
                        if self.menu_selection == MenuSelection::Duration {
                            self.session_duration =
                                self.session_duration.saturating_sub(15).max(15);
                        } else if self.menu_selection == MenuSelection::Language
                            && self.custom_file.is_none()
                        {
                            let langs: Vec<Language> = Language::iter().collect();
                            let current_idx = langs
                                .iter()
                                .position(|l| l == &self.selected_language)
                                .unwrap_or(0);
                            let prev_idx = if current_idx == 0 {
                                langs.len() - 1
                            } else {
                                current_idx - 1
                            };
                            self.selected_language = langs[prev_idx].clone();
                            self.words = self.selected_language.get_words();
                        }
                    }
                    KeyCode::Right => {
                        if self.menu_selection == MenuSelection::Duration {
                            self.session_duration = (self.session_duration + 15).min(300);
                        } else if self.menu_selection == MenuSelection::Language
                            && self.custom_file.is_none()
                        {
                            let langs: Vec<Language> = Language::iter().collect();
                            let current_idx = langs
                                .iter()
                                .position(|l| l == &self.selected_language)
                                .unwrap_or(0);
                            let next_idx = (current_idx + 1) % langs.len();
                            self.selected_language = langs[next_idx].clone();
                            self.words = self.selected_language.get_words();
                        }
                    }
                    _ => {}
                }
            }
            AppState::Typing => {
                if self.start_time.is_none() {
                    self.start_time = Some(Instant::now());
                }

                match key.code {
                    KeyCode::Char(c) => {
                        if self.typed_text.len() < self.target_text.len() {
                            self.typed_text.push(c);

                            // Auto-skip space for Japanese
                            if self.selected_language == Language::Japanese {
                                if let Some(next_c) = self.target_text.chars().nth(self.typed_text.chars().count()) {
                                    if next_c == ' ' || next_c == '　' {
                                        self.typed_text.push(next_c);
                                    }
                                }
                            }
                        }
                    }
                    KeyCode::Backspace => {
                        if let Some(popped) = self.typed_text.pop() {
                            if self.selected_language == Language::Japanese && (popped == ' ' || popped == '　') {
                                self.typed_text.pop();
                            }
                        }
                    }
                    KeyCode::Esc => {
                        return true;
                    } // Need to propagate the exit signal here if I use it but we're taking care of it outside now
                    _ => {}
                }

                // Auto end if we reach the end of the text
                if self.typed_text.len() >= self.target_text.len() {
                    self.end_session();
                }
            }
            AppState::Results => match key.code {
                KeyCode::Enter => self.start_typing(),
                KeyCode::Char('r') => self.start_typing(),
                KeyCode::Char('m') => self.state = AppState::Menu,
                _ => {}
            },
        }
        false
    }
}
