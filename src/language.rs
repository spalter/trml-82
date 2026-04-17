use strum::EnumIter;

/// Represents the target words language dictionary to use when testing
#[derive(Clone, Debug, Default, PartialEq, EnumIter)]
pub enum Language {
    #[default]
    English,
    German,
    Spanish,
}

impl std::fmt::Display for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}

impl Language {
    /// Localized display name for the language
    pub fn name(&self) -> &'static str {
        match self {
            Language::English => "English",
            Language::German => "Deutsch",
            Language::Spanish => "Español",
        }
    }

    /// Translates the application title
    pub fn t_app_title(&self) -> &'static str {
        match self {
            Language::English => "Terminal Typing Test",
            Language::German => "Terminal Tipptest",
            Language::Spanish => "Prueba de Escritura",
        }
    }

    pub fn t_guidance_use(&self) -> &'static str {
        match self {
            Language::English => "Use ",
            Language::German => "Nutze ",
            Language::Spanish => "Usa ",
        }
    }

    pub fn t_guidance_updown(&self) -> &'static str {
        match self {
            Language::English => "UP/DOWN",
            Language::German => "AUF/AB",
            Language::Spanish => "ARRIBA/ABAJO",
        }
    }

    pub fn t_guidance_select(&self) -> &'static str {
        match self {
            Language::English => " to select, ",
            Language::German => " zur Wahl, ",
            Language::Spanish => " para elegir, ",
        }
    }

    pub fn t_guidance_leftright(&self) -> &'static str {
        match self {
            Language::English => "LEFT/RIGHT",
            Language::German => "LINKS/RECHTS",
            Language::Spanish => "IZQ/DER",
        }
    }

    pub fn t_guidance_change(&self) -> &'static str {
        match self {
            Language::English => " to change.",
            Language::German => " zum Ändern.",
            Language::Spanish => " para cambiar.",
        }
    }

    pub fn t_session_length(&self, secs: u64) -> String {
        match self {
            Language::English => format!(" < Session Length: {:>3} seconds > ", secs),
            Language::German => format!(" < Dauer: {:>3} Sekunden > ", secs),
            Language::Spanish => format!(" < Duración: {:>3} segundos > ", secs),
        }
    }

    pub fn t_custom_file(&self, file: &str) -> String {
        match self {
            Language::English => format!(" Custom File: {} ", file),
            Language::German => format!(" Eigene Datei: {} ", file),
            Language::Spanish => format!(" Archivo Propio: {} ", file),
        }
    }

    pub fn t_language_selector(&self) -> String {
        match self {
            Language::English => format!(" < Language: {:>10} > ", self.name()),
            Language::German => format!(" < Sprache: {:>10} > ", self.name()),
            Language::Spanish => format!(" < Idioma: {:>10} > ", self.name()),
        }
    }

    pub fn t_start_typing(&self) -> &'static str {
        match self {
            Language::English => " [ START TYPING TEST ] ",
            Language::German => " [ TIPGTEST STARTEN ] ",
            Language::Spanish => " [ INICIAR PRUEBA ] ",
        }
    }

    pub fn t_press_esc(&self) -> &'static str {
        match self {
            Language::English => "Press ESC to quit",
            Language::German => "ESC drücken zum Beenden",
            Language::Spanish => "Presiona ESC para salir",
        }
    }

    pub fn t_time_remaining(&self, secs: u64) -> String {
        match self {
            Language::English => format!("Time Remaining: {}s", secs),
            Language::German => format!("Verbleibende Zeit: {}s", secs),
            Language::Spanish => format!("Tiempo restante: {}s", secs),
        }
    }

    pub fn t_keep_typing(&self) -> &'static str {
        match self {
            Language::English => "Keep typing... ESC to quit.",
            Language::German => "Tippe weiter... ESC zum Beenden.",
            Language::Spanish => "Sigue escribiendo... ESC para salir.",
        }
    }

    pub fn t_test_complete(&self) -> &'static str {
        match self {
            Language::English => "Test Complete!",
            Language::German => "Test Beendet!",
            Language::Spanish => "¡Prueba Completada!",
        }
    }

    pub fn t_results_title(&self) -> &'static str {
        match self {
            Language::English => " Results ",
            Language::German => " Ergebnisse ",
            Language::Spanish => " Resultados ",
        }
    }

    pub fn t_wpm(&self, wpm: f64) -> String {
        match self {
            Language::English => format!("WPM:      {:.1}", wpm),
            Language::German => format!("WPM:      {:.1}", wpm),
            Language::Spanish => format!("PPM:      {:.1}", wpm),
        }
    }

    pub fn t_accuracy(&self, accuracy: f64) -> String {
        match self {
            Language::English => format!("Accuracy: {:.1}%", accuracy),
            Language::German => format!("Genauigkeit: {:.1}%", accuracy),
            Language::Spanish => format!("Precisión: {:.1}%", accuracy),
        }
    }

    pub fn t_errors(&self, errors: usize) -> String {
        match self {
            Language::English => format!("Errors:   {}", errors),
            Language::German => format!("Fehler:   {}", errors),
            Language::Spanish => format!("Errores:  {}", errors),
        }
    }

    pub fn t_retry_hint(&self) -> &'static str {
        match self {
            Language::English => "Press R or ENTER to retry.",
            Language::German => "R oder ENTER zum Wiederholen.",
            Language::Spanish => "R o ENTER para reintentar.",
        }
    }

    pub fn t_menu_hint(&self) -> &'static str {
        match self {
            Language::English => "Press M to return to Menu.",
            Language::German => "M drücken fürs Menü.",
            Language::Spanish => "M para volver al Menú.",
        }
    }

    /// Loads a built-in pre-defined word dictionary for the `Language` variant.
    ///
    /// Using macro `include_str!` it bundles static text dictionaries directly
    /// into the binary.
    /// 
    /// # Returns
    /// 
    /// A `Vec<String>` of unique target words ready for shuffling.
    pub fn get_words(&self) -> Vec<String> {
        let content = match self {
            Language::English => include_str!("../assets/english.txt"),
            Language::German => include_str!("../assets/german.txt"),
            Language::Spanish => include_str!("../assets/spanish.txt"),
        };
        content.split_whitespace().map(|s| s.to_string()).collect()
    }
}
