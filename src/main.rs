use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{prelude::*, widgets::*};
use std::io;

// 1. Define the Task Structure and Statuses
struct Task {
    text: String,
    status: Status,
}

#[derive(PartialEq)]
enum Status {
    Incomplete,
    Pending,
    Done,
    ToRevisit,
}

impl Status {
    fn to_str(&self) -> (&str, Color) {
        match self {
            Status::Incomplete => ("○ Incomplete", Color::Red),
            Status::Pending => ("◑ Pending", Color::Yellow),
            Status::Done => ("✔ Done", Color::Green),
            Status::ToRevisit => ("⚠ Revisit", Color::Magenta),
        }
    }
}

fn main() -> Result<(), io::Error> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Initial Data
    let mut tasks = vec![
        Task { text: String::from("Learn Rust Ownership"), status: Status::Incomplete },
        Task { text: String::from("Build GitHub Portfolio"), status: Status::Pending },
    ];
    let mut selected_index = 0;

    // Main Loop
    loop {
        terminal.draw(|f| {
            let size = f.size();
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .margin(2)
                .constraints([Constraint::Length(3), Constraint::Min(0), Constraint::Length(3)])
                .split(size);

            // Header
            let header = Paragraph::new("🦀 Modern Rust Task Manager")
                .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
                .alignment(Alignment::Center)
                .block(Block::default().borders(Borders::ALL).border_type(BorderType::Rounded));
            f.render_widget(header, chunks[0]);

            // Task List
            let items: Vec<ListItem> = tasks.iter().enumerate().map(|(i, task)| {
                let (status_text, status_color) = task.status.to_str();
                let style = if i == selected_index {
                    Style::default().bg(Color::Indexed(236)).fg(Color::White)
                } else {
                    Style::default()
                };
                
                ListItem::new(Line::from(vec![
                    Span::styled(format!("{:<12} ", status_text), Style::default().fg(status_color)),
                    Span::raw(&task.text),
                ])).style(style)
            }).collect();

            let list = List::new(items)
                .block(Block::default().title(" Tasks ").borders(Borders::ALL))
                .highlight_symbol(">> ");
            f.render_widget(list, chunks[1]);

            // Footer / Instructions
            let footer = Paragraph::new("↑/↓: Navigate | 1: Incomplete | 2: Pending | 3: Done | 4: Revisit | q: Quit")
                .alignment(Alignment::Center);
            f.render_widget(footer, chunks[2]);
        })?;

        // Handle Input
        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Char('q') => break,
                KeyCode::Down => if selected_index < tasks.len() - 1 { selected_index += 1 },
                KeyCode::Up => if selected_index > 0 { selected_index -= 1 },
                KeyCode::Char('1') => tasks[selected_index].status = Status::Incomplete,
                KeyCode::Char('2') => tasks[selected_index].status = Status::Pending,
                KeyCode::Char('3') => tasks[selected_index].status = Status::Done,
                KeyCode::Char('4') => tasks[selected_index].status = Status::ToRevisit,
                _ => {}
            }
        }
    }

    // Restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, DisableMouseCapture)?;
    terminal.show_cursor()?;

    Ok(())
}
