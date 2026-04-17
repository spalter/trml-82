use clap::Parser;
use std::fs;

mod app;
mod language;
mod ui;

use app::{App, AppState};
use language::Language;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
/// Command line arguments for TRML typing test.
/// Defines runtime configuration options.
struct Args {
    /// Duration of the test in seconds
    #[arg(short, long, default_value_t = 60)]
    duration: u64,

    /// Path to custom words file
    #[arg(short, long)]
    file: Option<String>,

    /// Word list language to use (if no file is provided)
    #[arg(short, long, default_value = "english")]
    language: String,

    /// Skip menu and start typing immediately
    #[arg(short, long)]
    quickstart: bool,
}

/// Entrypoint for TRML typing test.
///
/// Sets up the panic hook, argument parser, environment,
/// and terminal renderer wrapper around the internal app loop.
fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;

    let args = Args::parse();

    let mut words = Vec::new();
    if let Some(f) = &args.file {
        if let Ok(content) = fs::read_to_string(f) {
            words = content.split_whitespace().map(|s| s.to_string()).collect();
        } else {
            eprintln!("Could not read custom file. Falling back to default.");
        }
    }

    let initial_lang = match args.language.to_lowercase().as_str() {
        "german" => Language::German,
        "spanish" => Language::Spanish,
        _ => Language::English,
    };

    if words.is_empty() {
        words = initial_lang.get_words();
    }

    let mut app_state = App::new(args.duration, args.file.clone(), words);
    if args.file.is_none() {
        app_state.selected_language = initial_lang;
    }

    if args.quickstart {
        app_state.start_typing();
    }

    let mut terminal = ratatui::init();

    let app_result = run_app(&mut terminal, &mut app_state);

    ratatui::restore();
    app_result?;

    Ok(())
}

/// Main application event loop.
/// 
/// Handles periodic drawing to the terminal and key event interception.
/// It coordinates directly with the `App` state to process ticks and events.
/// 
/// # Arguments
/// 
/// * `terminal` - A ratatui generic default terminal backend
/// * `app` - A mutable reference to the `App` core state
/// 
/// # Returns
/// 
/// Standard thread output I/O result depending on the execution.
fn run_app(terminal: &mut ratatui::DefaultTerminal, app: &mut App) -> std::io::Result<()> {
    loop {
        // Default timeout to keep the app responsive if not in a timer
        let mut timeout = std::time::Duration::from_millis(50);

        // Handle timer timeout
        if let AppState::Typing = app.state {
            if let Some(start) = app.start_time {
                let elapsed = start.elapsed();
                let elapsed_secs = elapsed.as_secs();

                if elapsed_secs >= app.session_duration {
                    app.end_session();
                } else {
                    if elapsed_secs > app.last_elapsed_secs {
                        app.last_elapsed_secs = elapsed_secs;
                        app.needs_redraw = true;
                    }

                    let sub_sec = elapsed.subsec_millis() as u64;
                    let to_next_sec = 1000u64.saturating_sub(sub_sec);
                    timeout = std::time::Duration::from_millis(to_next_sec);
                }
            }
        }

        if app.needs_redraw {
            terminal.draw(|f| ui::render(app, f))?;
            app.needs_redraw = false;
        }

        // Poll for event
        if crossterm::event::poll(timeout)? {
            let event = crossterm::event::read()?;
            match event {
                crossterm::event::Event::Key(key) if key.kind == crossterm::event::KeyEventKind::Press => {
                    // Quick breakout handling
                    if key.code == crossterm::event::KeyCode::Esc {
                        break;
                    }
                    if key.code == crossterm::event::KeyCode::Char('c')
                        && key.modifiers.contains(crossterm::event::KeyModifiers::CONTROL)
                    {
                        break;
                    }

                    // Hand down into our app logic
                    app.handle_key(key);
                }
                crossterm::event::Event::Resize(_, _) => {
                    app.needs_redraw = true;
                }
                _ => {}
            }
        }
    }
    Ok(())
}
