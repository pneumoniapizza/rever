mod git;

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::widgets::{Block, Paragraph};

fn main() -> std::io::Result<()> {
    ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| {
                let border = Block::bordered().title(" rever ");
                let text = Paragraph::new("welcome to rever - press 'q' to quit")
                    .block(border);
                frame.render_widget(text, frame.area());
            })?;

            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press && key.code == KeyCode::Char('q') {
                    return Ok(());
                }
            }
        }
    })
}
