use crate::app::{App, AppState, MenuSelection};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Borders, LineGauge, Paragraph, Wrap},
};

/// Helper function to create a centered rectangle with max width/height constraints
/// 
/// # Arguments
/// 
/// * `max_width` - The maximum width of the centered rectangle
/// * `max_height` - The maximum height of the centered rectangle
/// * `r` - The available area to center within
/// 
/// # Returns
/// 
/// A `Rect` that is centered within `r` and does not exceed the specified max dimensions
fn centered_rect(max_width: u16, max_height: u16, r: Rect) -> Rect {
    let width = max_width.min(r.width);
    let height = max_height.min(r.height);
    let x = r.x + (r.width.saturating_sub(width)) / 2;
    let y = r.y + (r.height.saturating_sub(height)) / 2;
    Rect { x, y, width, height }
}

pub fn render(app: &App, frame: &mut Frame) {
    // Restrict the UI to a maximum width to maintain good reading line length,
    // and a max height so it stays vertically centered on large displays.
    let area = centered_rect(80, 24, frame.area());

    match app.state {
        AppState::Menu => render_menu(app, frame, area),
        AppState::Typing => render_typing(app, frame, area),
        AppState::Results => render_results(app, frame, area),
    }
}

/// Renders the interactive configuration menu UI block
///
/// Modifies the `ratatui` widgets allowing visually modifying setup parameters
/// for lengths and languages prior to kicking off a typing test.
///
/// # Arguments
///
/// * `app` - Reference to active app config variables
/// * `frame` - Terminal layout canvas targeting area draws
/// * `area`  - Boundary rect constraining the view space
fn render_menu(app: &App, frame: &mut Frame, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(1),
            Constraint::Length(3),
        ])
        .split(area);

    let title = Paragraph::new(app.selected_language.t_app_title())
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::BOTTOM));

    frame.render_widget(title, chunks[0]);

    let duration_style = if app.menu_selection == MenuSelection::Duration {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
    };

    let language_style = if app.menu_selection == MenuSelection::Language {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
    };

    let start_style = if app.menu_selection == MenuSelection::Start {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().dark_gray()
    };

    let mut menu_text = vec![
        Line::from(vec![
            Span::raw(app.selected_language.t_guidance_use()),
            Span::raw(app.selected_language.t_guidance_updown()).bold(),
            Span::raw(app.selected_language.t_guidance_select()),
            Span::raw(app.selected_language.t_guidance_leftright()).bold(),
            Span::raw(app.selected_language.t_guidance_change()),
        ])
        .alignment(Alignment::Center),
        Line::from(""),
        Line::from(vec![Span::styled(
            app.selected_language.t_session_length(app.session_duration),
            duration_style,
        )])
        .alignment(Alignment::Center),
    ];

    if let Some(f) = &app.custom_file {
        menu_text.push(
            Line::from(vec![Span::styled(
                app.selected_language.t_custom_file(f),
                Style::default().dark_gray(),
            )])
            .alignment(Alignment::Center),
        );
    } else {
        menu_text.push(
            Line::from(vec![Span::styled(
                app.selected_language.t_language_selector(),
                language_style,
            )])
            .alignment(Alignment::Center),
        );
    }

    menu_text.push(Line::from(""));
    menu_text.push(
        Line::from(vec![Span::styled(app.selected_language.t_start_typing(), start_style)])
            .alignment(Alignment::Center),
    );

    let menu = Paragraph::new(menu_text).block(Block::default().borders(Borders::NONE));

    frame.render_widget(menu, chunks[1]);

    let footer = Paragraph::new(app.selected_language.t_press_esc())
        .alignment(Alignment::Center)
        .dark_gray();

    frame.render_widget(footer, chunks[2]);
}

/// Renders the active interactive playing field area.
/// 
/// Tracks remaining duration in seconds mapped dynamically to a Gauge visualization.
/// Evaluates keys typed from User against expected target chunks styling strings with
/// Color parameters for Green(Correct) vs Red(Mistake) indicators and Underline cursor focus.
///
/// # Arguments
///
/// * `app` - Reference to active text matching buffers and timers tracking stats
/// * `frame` - Terminal layout canvas targeting area draws
/// * `area`  - Centered boundary rect avoiding ultrawide edge bleeding.
fn render_typing(app: &App, frame: &mut Frame, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints([
            Constraint::Length(1), // Timer
            Constraint::Length(1), // LineGauge
            Constraint::Length(1), // Spacer
            Constraint::Min(1),    // Text area
            Constraint::Length(1), // Footer
        ])
        .split(area);

    // Timer logic
    let (elapsed, remaining) = if let Some(start) = app.start_time {
        let e = start.elapsed().as_secs_f64();
        let r = app.session_duration.saturating_sub(e as u64);
        (e, r)
    } else {
        (0.0, app.session_duration)
    };

    let progress = (elapsed / app.session_duration as f64).clamp(0.0, 1.0);

    let color = if remaining <= 10 {
        Color::Red
    } else {
        Color::Yellow
    };

    let timer_text = Paragraph::new(app.selected_language.t_time_remaining(remaining))
        .alignment(Alignment::Center)
        .style(Style::default().fg(color));

    frame.render_widget(timer_text, chunks[0]);

    let timer_gauge = LineGauge::default()
        .filled_style(Style::default().fg(color))
        .unfilled_style(Style::default().fg(Color::DarkGray))
        .label("")
        .ratio(1.0 - progress);

    frame.render_widget(timer_gauge, chunks[1]);

    // Build colorful spans for the typing text based on correct/incorrect
    let mut spans = Vec::new();
    let typed_chars: Vec<char> = app.typed_text.chars().collect();
    let target_chars: Vec<char> = app.target_text.chars().collect();

    for (i, &target_c) in target_chars.iter().enumerate() {
        if i < typed_chars.len() {
            let typed_c = typed_chars[i];
            if typed_c == target_c {
                // Correct -> Primary terminal color (Reset)
                spans.push(Span::styled(
                    target_c.to_string(),
                    Style::default().fg(Color::Reset),
                ));
            } else {
                // Incorrect -> Red
                // If it's a space mismatch, red background looks better
                if target_c == ' ' || target_c == '　' {
                    spans.push(Span::styled(target_c.to_string(), Style::default().bg(Color::Red)));
                } else {
                    spans.push(Span::styled(
                        target_c.to_string(),
                        Style::default().fg(Color::Red),
                    ));
                }
            }
        } else if i == typed_chars.len() {
            // Underline the current cursor position
            spans.push(Span::styled(
                target_c.to_string(),
                Style::default()
                    .fg(Color::DarkGray)
                    .underline_color(color)
                    .add_modifier(Modifier::UNDERLINED),
            ));
        } else {
            // Untyped -> Muted / Dark Gray
            spans.push(Span::styled(
                target_c.to_string(),
                Style::default().fg(Color::DarkGray),
            ));
        }
    }

    let text_paragraph = Paragraph::new(Line::from(spans))
        .wrap(Wrap { trim: true })
        .block(Block::default());

    frame.render_widget(text_paragraph, chunks[3]);

    let footer = Paragraph::new(app.selected_language.t_keep_typing())
        .alignment(Alignment::Center)
        .dark_gray();

    frame.render_widget(footer, chunks[4]);
}

/// Renders the test conclusion statistics overview screen panel.
/// 
/// Shows user total duration typed text WPM (words per minute),
/// Total Percentage precision, and explicit mistake count.
/// Displays instructions allowing retry or application reset shortcuts.
fn render_results(app: &App, frame: &mut Frame, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(5)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(1),
        ])
        .split(area);

    let title_widget = Paragraph::new(app.selected_language.t_results_title())
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::BOTTOM));

    frame.render_widget(title_widget, chunks[0]);

    let results_text = vec![
        Line::from(""),
        Line::from(Span::styled(
            app.selected_language.t_test_complete(),
            Style::default()
                .add_modifier(Modifier::BOLD)
                .fg(Color::Cyan),
        )),
        Line::from(""),
        Line::from(app.selected_language.t_wpm(app.wpm)),
        Line::from(app.selected_language.t_accuracy(app.accuracy)),
        Line::from(app.selected_language.t_errors(app.errors)),
        Line::from(""),
        Line::from(app.selected_language.t_retry_hint()),
        Line::from(app.selected_language.t_menu_hint()),
        Line::from(app.selected_language.t_press_esc()),
    ];

    let p = Paragraph::new(results_text)
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::NONE));

    frame.render_widget(p, chunks[1]);
}
