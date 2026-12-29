use std::process::Command;

use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode},
    layout::Constraint,
    style::{Color, Modifier, Style},
    widgets::{Block, Row, Table, TableState},
};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct SystemdUnit {
    unit: String,
    load: String,
    active: String,
    sub: String,
    description: String,
}
#[derive(Debug, Deserialize)]
struct ListUnits(Vec<SystemdUnit>);

impl ListUnits {
    fn new() -> Self {
        let output = Command::new("systemctl")
            .args(["--user", "--output", "json", "list-units"])
            .output()
            .unwrap();
        serde_json::from_slice(&output.stdout).unwrap()
    }
}

fn main() {
    ratatui::run(app).unwrap();
}

fn app(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let units = ListUnits::new();
    let mut state = TableState::default().with_selected(Some(0));
    loop {
        terminal.draw(|frame| {
            render_table(frame, &units, &mut state);
        })?;
        if let Event::Key(key) = event::read()? {
            #[expect(clippy::wildcard_enum_match_arm)]
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => break,
                KeyCode::Down | KeyCode::Char('j') => state.select_next(),
                KeyCode::Up | KeyCode::Char('k') => state.select_previous(),
                KeyCode::Home => state.select_first(),
                KeyCode::End => state.select_last(),
                _ => {}
            }
        }
    }
    Ok(())
}

fn render_table(frame: &mut Frame<'_>, units: &ListUnits, state: &mut TableState) {
    let header = Row::new(["UNIT", "LOAD", "ACTIVE", "SUB", "DESCRIPTION"])
        .style(
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
        .bottom_margin(1);
    let rows = units.0.iter().map(|i| {
        Row::new(vec![
            i.unit.as_str(),
            i.load.as_str(),
            i.active.as_str(),
            i.sub.as_str(),
            i.description.as_str(),
        ])
    });

    let widths = [
        Constraint::Fill(1),
        Constraint::Fill(1),
        Constraint::Fill(1),
        Constraint::Fill(1),
        Constraint::Fill(1),
    ];

    let table = Table::new(rows, widths)
        .header(header)
        .block(Block::bordered().title("Users"))
        .column_spacing(2)
        .row_highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(">> ");

    frame.render_stateful_widget(table, frame.area(), state);
}
