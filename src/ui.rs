use emojis::Group;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph};
use ratatui::Frame;

use crate::app::{App, Row};

pub fn render(frame: &mut Frame, app: &App) {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(frame.area());

    let header_text = if app.clipboard.buffer().is_empty() {
        format!("> {}", app.query)
    } else {
        format!("> {}     buffer: {}", app.query, app.clipboard.buffer())
    };
    let query = Paragraph::new(header_text)
        .block(Block::default().borders(Borders::ALL).title("emoji"));
    frame.render_widget(query, layout[0]);

    let items: Vec<ListItem> = app
        .rows
        .iter()
        .map(|row| match row {
            Row::Header(g) => ListItem::new(Line::from(Span::styled(
                format!("── {} ──", group_name(*g)),
                Style::default()
                    .fg(Color::DarkGray)
                    .add_modifier(Modifier::BOLD),
            ))),
            Row::RecentHeader => ListItem::new(Line::from(Span::styled(
                "── Recent ──",
                Style::default()
                    .fg(Color::DarkGray)
                    .add_modifier(Modifier::BOLD),
            ))),
            Row::Emoji(e) => {
                let marker = if e.skin_tones().is_some() { "▸" } else { " " };
                ListItem::new(Line::from(format!(
                    "{} {}  {}",
                    marker,
                    e.as_str(),
                    e.name()
                )))
            }
            Row::Variant(e) => ListItem::new(Line::from(Span::styled(
                format!("    {}  {}", e.as_str(), e.name()),
                Style::default().fg(Color::Gray),
            ))),
        })
        .collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL))
        .highlight_style(Style::default().add_modifier(Modifier::REVERSED));

    let mut state = ListState::default();
    if !app.rows.is_empty() {
        state.select(Some(app.cursor));
    }
    frame.render_stateful_widget(list, layout[1], &mut state);

    let help = Line::from(Span::styled(
        "↑/↓ move   PgUp/PgDn jump group   Enter pick   Tab variants   Esc quit",
        Style::default().fg(Color::DarkGray),
    ));
    frame.render_widget(Paragraph::new(help), layout[2]);
}

fn group_name(g: Group) -> &'static str {
    match g {
        Group::SmileysAndEmotion => "Smileys & Emotion",
        Group::PeopleAndBody => "People & Body",
        Group::AnimalsAndNature => "Animals & Nature",
        Group::FoodAndDrink => "Food & Drink",
        Group::TravelAndPlaces => "Travel & Places",
        Group::Activities => "Activities",
        Group::Objects => "Objects",
        Group::Symbols => "Symbols",
        Group::Flags => "Flags",
    }
}
