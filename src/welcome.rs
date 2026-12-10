use std::{
    io,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Layout},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, BorderType, Borders, Paragraph},
    Terminal,
};

pub fn select(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    interrupted: &AtomicBool,
    color: bool,
) -> io::Result<Option<String>> {
    let started = Instant::now();
    let timeout = Duration::from_secs(5);
    let mut french = false;
    loop {
        if interrupted.load(Ordering::Relaxed) {
            return Ok(None);
        }
        let remaining = timeout
            .saturating_sub(started.elapsed())
            .as_secs_f64()
            .ceil() as u64;
        terminal.draw(|frame| {
            let style = if color {
                Style::default()
                    .fg(Color::Rgb(230, 225, 238))
                    .bg(Color::Rgb(12, 8, 18))
            } else {
                Style::default()
            };
            let accent = if color {
                style.fg(Color::Rgb(168, 85, 247))
            } else {
                style
            };
            frame.render_widget(Block::default().style(style), frame.area());
            let vertical = Layout::vertical([
                Constraint::Min(0),
                Constraint::Length(12),
                Constraint::Min(0),
            ])
            .split(frame.area());
            let horizontal = Layout::horizontal([
                Constraint::Min(0),
                Constraint::Length(54),
                Constraint::Min(0),
            ])
            .split(vertical[1]);
            let block = Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(accent);
            let inside = block.inner(horizontal[1]);
            frame.render_widget(block, horizontal[1]);
            let selected = accent.add_modifier(Modifier::BOLD);
            let lines = vec![
                Line::from(""),
                Line::styled("qbpg OS", selected),
                Line::from(""),
                Line::from("Language:"),
                Line::styled(
                    if french { "  English" } else { "> English" },
                    if french { style } else { selected },
                ),
                Line::styled(
                    if french { "> Français" } else { "  Français" },
                    if french { selected } else { style },
                ),
                Line::from(""),
                Line::from(if french {
                    "Haut/Bas : choisir    Entrée : ouvrir"
                } else {
                    "Up/Down: select    Enter: open"
                }),
                Line::from(if french {
                    format!("Ouverture dans {remaining} s")
                } else {
                    format!("Opening in {remaining} s")
                }),
            ];
            frame.render_widget(
                Paragraph::new(lines)
                    .alignment(Alignment::Center)
                    .style(style),
                inside,
            );
        })?;
        if started.elapsed() >= timeout {
            return Ok(Some(if french { "fr" } else { "en" }.into()));
        }
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Release {
                    continue;
                }
                match key.code {
                    KeyCode::Up | KeyCode::Down => french = !french,
                    KeyCode::Enter => return Ok(Some(if french { "fr" } else { "en" }.into())),
                    KeyCode::Esc | KeyCode::Char('q' | 'Q') => return Ok(None),
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        return Ok(None)
                    }
                    _ => {}
                }
            }
        }
    }
}
