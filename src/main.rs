mod git;

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::widgets::{Block, List, ListState, Paragraph};
use ratatui::layout::{Constraint, Layout};
use ratatui::style::Style;

fn main() -> std::io::Result<()> {
    let commits = git::fetch_commits(30).unwrap_or_default();
    let mut list_state = ListState::default();
    list_state.select_first();

    let mut current_diff = String::new();
    if let Some(first) = commits.first() {
        current_diff = git::fetch_commit_diff(&first.hash)
            .unwrap_or_else(|e| e);
    }
 
    ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| {
                let [left, right] = Layout::horizontal([
                    Constraint::Percentage(40),
                    Constraint::Percentage(60),
                ])
                    .areas(frame.area());

                let items: Vec<String> = commits 
                    .iter()
                    .map(|c| format!("{} {}", c.hash, c.message))
                    .collect();

                let list = List::new(items)
                    .block(Block::bordered().title(" Commits "))
                    .highlight_symbol("> ")
                    .highlight_style(Style::new().reversed());

                frame.render_stateful_widget(list, left, &mut list_state);

                let preview = Paragraph::new(current_diff.as_str())
                    .block(Block::bordered().title(" Diff "));

                frame.render_widget(preview, right);
            })?;

            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match key.code {
                        KeyCode::Char('q') => return Ok(()),
                        KeyCode::Char('j') | KeyCode::Down => list_state.select_next(),
                        KeyCode::Char('k') | KeyCode::Up => list_state.select_previous(),
                        _ => {}
                    }

                    if let Some(i) = list_state.selected() {
                        if let Some(commit) = commits.get(i) {
                            current_diff = git::fetch_commit_diff(&commit.hash)
                                .unwrap_or_else(|e| e);
                        }
                    }
                }
            }
        }
    })
}
