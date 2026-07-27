mod game;
use game::Game;
mod terminal;
use terminal::Terminal;
mod position;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut terminal = Terminal::new(20, 10);
    terminal.setup_screen()?;
    let mut game = Game::new();
    game.run(&mut terminal)?;
    game.over(&mut terminal)?;
    Ok(())
}
