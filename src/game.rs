mod food;
use food::Food;
mod board;
pub mod snake;
use crate::Terminal;
use crate::position::Position;
use crate::terminal::Resolution;
use board::Board;
use crossterm::event;
use crossterm::event::Event;
use crossterm::event::KeyCode;
use rand::RngExt;
use snake::{Direction, Node, Snake};
use std::time::{Duration, Instant};

pub struct Game {
    pub scores: u16,
}

impl Game {
    pub fn new() -> Self {
        Self { scores: 0 }
    }

    fn collide_with_snake(&self, col: u16, row: u16, snake: &Snake) -> bool {
        let mut is_collide: bool = false;
        for part in &snake.body {
            if col == part.position.col && row == part.position.row {
                is_collide = true;
                break;
            }
        }
        is_collide
    }

    pub fn spawn_food(&self, resolution: &Resolution, snake: &Snake) -> Food {
        let mut col = rand::rng().random_range(1..resolution.cols - 1);
        let mut row = rand::rng().random_range(1..resolution.rows - 1);
        loop {
            if self.collide_with_snake(col, row, &snake) == false {
                break;
            }
            col = rand::rng().random_range(1..resolution.cols - 1);
            row = rand::rng().random_range(1..resolution.rows - 1);
        }
        let position = Position { col: col, row: row };
        Food::new(position)
    }

    fn move_snake(&self, event: &event::Event, snake: &mut Snake) -> bool {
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

    pub fn run(&mut self, terminal: &mut Terminal) -> Result<(), Box<dyn std::error::Error>> {
        let board: Board = Board::new();
        board.draw(terminal)?;

        let mut snake = Snake {
            direction: Direction::Right, // moves to right by default
            body: vec![
                Node {
                    position: Position { row: 5, col: 4 },
                },
                Node {
                    position: Position { row: 5, col: 3 },
                },
            ],
        };

        let mut food = self.spawn_food(&terminal.resolution, &snake);

        food.print(&mut terminal.stdout)?;

        loop {
            snake.add_head();

            match snake.direction {
                Direction::Left => {
                    snake.body[0].position.col -= 1;
                }
                Direction::Right => {
                    snake.body[0].position.col += 1;
                }
                Direction::Up => {
                    snake.body[0].position.row -= 1;
                }
                Direction::Down => {
                    snake.body[0].position.row += 1;
                }
            }

            if board.border.check(
                &terminal.resolution,
                snake.body[0].position.col,
                snake.body[0].position.row,
            ) || snake.collide_with_body()
            {
                break Ok(());
            }

            snake.print(&mut terminal.stdout)?;

            let mut last_event = None;
            let start = Instant::now();
            while start.elapsed() < Duration::from_millis(500) {
                if event::poll(Duration::from_millis(10))? {
                    last_event = Some(event::read()?);
                }
            }

            if let Some(event) = last_event {
                if !self.move_snake(&event, &mut snake) {
                    break Ok(());
                }
            }

            if !snake.eaten_food(&food) {
                snake.remove_tail(&mut terminal.stdout)?;
            } else {
                self.scores += 1;
                food = self.spawn_food(&terminal.resolution, &snake);
                food.print(&mut terminal.stdout)?;
            }
        }
    }

    pub fn over(&self, terminal: &mut Terminal) -> Result<(), Box<dyn std::error::Error>> {
        terminal.clear()?;
        println!("Game Over!");
        println!("Your scores: {}", self.scores);
        Ok(())
    }
}
