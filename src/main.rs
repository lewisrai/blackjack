use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind};

mod card;
mod game;
use game::{Game, Input};
mod tui;
use tui::TUI;

fn main() -> std::io::Result<()> {
    let mut game = Game::new();
    let mut tui = TUI::new();

    loop {
        tui.draw(&game)?;

        let mut input = Input::None;

        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Char('h') => input = Input::Hit,
                    KeyCode::Char('s') => input = Input::Stay,
                    KeyCode::Char('p') => input = Input::Play,
                    KeyCode::Char('i') => input = Input::IncreaseBet,
                    KeyCode::Char('d') => input = Input::DecreaseBet,
                    _ => (),
                }
            }
        }

        game.update(input);
    }

    ratatui::restore();
    Ok(())
}
