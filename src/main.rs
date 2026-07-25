use crossterm::event;
use crossterm::event::Event;
use crossterm::event::KeyCode;
mod game;
use game::Game;
mod terminal;
use game::snake::{Direction, Snake};
use terminal::{Resolution, Terminal};

#[derive(Debug, Copy, Clone)]
struct Coordinates {
    col: u16,
    row: u16,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut terminal = Terminal::new(20, 10);
    terminal.setup_screen()?;
    terminal.draw_border()?;
    let mut game = Game::new();
    game.run(&mut terminal)?;
    game.over(&mut terminal)?;
    Ok(())
}

fn check_border(resolution: &Resolution, current_col: u16, current_row: u16) -> bool {
    if current_col == 0
        || current_col == resolution.cols - 1
        || current_row == 0
        || current_row == resolution.rows - 1
    {
        return true;
    }
    false
}

fn move_snake(event: &event::Event, snake: &mut Snake) -> bool {
    if let Event::Key(key_event) = event {
        match key_event.code {
            KeyCode::Up | KeyCode::Char('k') | KeyCode::Char('w') => {
                if snake.direction != Direction::Down {
                    snake.direction = Direction::Up;
                }
            }
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Char('s') => {
                if snake.direction != Direction::Up {
                    snake.direction = Direction::Down;
                }
            }
            KeyCode::Left | KeyCode::Char('h') | KeyCode::Char('a') => {
                if snake.direction != Direction::Right {
                    snake.direction = Direction::Left;
                }
            }
            KeyCode::Right | KeyCode::Char('l') | KeyCode::Char('d') => {
                if snake.direction != Direction::Left {
                    snake.direction = Direction::Right;
                }
            }
            KeyCode::Esc => {
                return false;
            }
            _ => {}
        }
    }
    true
}

fn collide_snake(col: u16, row: u16, snake: &Snake) -> bool {
    let mut is_collide: bool = false;
    for part in &snake.body {
        if col == part.coordinates.col && row == part.coordinates.row {
            is_collide = true;
            break;
        }
    }
    return is_collide;
}
