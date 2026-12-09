mod git;

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::widgets::{Block, List, ListState, Paragraph};
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Style, Styled};
use ratatui::text::Line;

fn main() -> std::io::Result<()> {
    let mut commits = git::fetch_commits(30).unwrap_or_default();
    let mut list_state = ListState::default();
    list_state.select_first();

    let mut current_diff = String::new();
    if let Some(first) = commits.first() {
        current_diff = git::fetch_commit_diff(&first.hash)
            .unwrap_or_else(|e| e);
    }

    let mut diff_scroll: u16 = 0;
 
    let mut status_msg = String::from("[j/k] Commits, [J/K] Scroll Diff, [r] Revert, [q] Quit.");
    let mut confirming_revert = false;

    ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| {
                let [main_area, status_area] = Layout::vertical([
                    Constraint::Fill(1),
                    Constraint::Length(1),
                ])
                    .areas(frame.area());

                let [left, right] = Layout::horizontal([
                    Constraint::Percentage(40),
                    Constraint::Percentage(60),
                ])
                    .areas(main_area);

                let items: Vec<String> = commits 
                    .iter()
                    .map(|c| format!("{} {}", c.hash, c.message))
                    .collect();

                let list = List::new(items)
                    .block(Block::bordered().title(" Commits "))
                    .highlight_symbol(" ")
                    .highlight_style(Style::new().reversed());

                frame.render_stateful_widget(list, left, &mut list_state);

                let diff_lines: Vec<Line> = current_diff
                    .lines()
                    .map(|line| {
                        if line.starts_with("+") {
                            Line::styled(line, Style::new().fg(Color::Green))
                        } else if line.starts_with('-') {
                            Line::styled(line, Style::new().fg(Color::Red))
                        } else if line.starts_with("@@") {
                            Line::styled(line, Style::new().fg(Color::Cyan))
                        } else {
                            Line::raw(line)
                        }
                    })
                    .collect();

                let preview = Paragraph::new(diff_lines).scroll((diff_scroll, 0))
                    .block(Block::bordered().title(" Diff "));

                frame.render_widget(preview, right);

                let status_bar = Paragraph::new(status_msg.as_str())
                    .style(Style::new().fg(Color::Yellow));
                frame.render_widget(status_bar, status_area);
            })?;

            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {

                    if confirming_revert {
                        if key.code == KeyCode::Char('y') {
                            if let Some(i) = list_state.selected() {
                                if let Some(commit) = commits.get(i) {
                                    match git::revert_commit(&commit.hash) {
                                        Ok(msg) => {
                                            status_msg = msg;
                                            commits = git::fetch_commits(30).unwrap_or_default();
                                            list_state.select_first();
                                            diff_scroll = 0;
                                        }
                                        Err(err) => {
                                            status_msg = err.replace('\n', " ");
                                        }
                                    }
                                }
                            }
                        } else {
                            status_msg = String::from("Revert cancelled");
                        }
                        confirming_revert = false;
                    } else {
                        match key.code {
                            KeyCode::Char('q') => return Ok(()),
                            KeyCode::Char('j') | KeyCode::Down => {
                                list_state.select_next();
                                diff_scroll = 0
                            }
                            KeyCode::Char('k') | KeyCode::Up => {
                                list_state.select_previous();
                                diff_scroll = 0
                            }
                            KeyCode::Char('J') | KeyCode::PageDown => {
                                diff_scroll = diff_scroll.saturating_add(1);
                            },
                            KeyCode::Char('K') | KeyCode::PageUp => {
                                diff_scroll = diff_scroll.saturating_sub(1);
                            },
                            KeyCode::Char('r') => {
                                if let Some(i) = list_state.selected() {
                                    if let Some(commit) = commits.get(i) {
                                        confirming_revert = true;
                                        status_msg = format!("Revert {} ({})? [y/n]", commit.hash, commit.message);
                                    }
                                }
                            },
                            _ => {}
                        }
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
