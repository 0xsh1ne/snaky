mod food;
pub mod snake;

use crate::Coordinates;
use crate::Terminal;
use crate::check_border;
use crate::game::food::Food;
use crate::move_snake;
use crossterm::event;
use snake::{Direction, Node, Snake};
use std::time::{Duration, Instant};

pub struct Game {
    pub scores: u16,
}

impl Game {
    pub fn new() -> Self {
        Self { scores: 0 }
    }
    pub fn run(&mut self, terminal: &mut Terminal) -> Result<(), Box<dyn std::error::Error>> {
        let mut snake = Snake {
            direction: Direction::Right, // moves to right by default
            body: vec![
                Node {
                    coordinates: Coordinates { row: 5, col: 4 },
                },
                Node {
                    coordinates: Coordinates { row: 5, col: 3 },
                },
            ],
        };

        let mut food = Food::new(&terminal.resolution, &snake);

        food.print(&mut terminal.stdout)?;

        loop {
            snake.add_head();

            match snake.direction {
                Direction::Left => {
                    snake.body[0].coordinates.col -= 1;
                }
                Direction::Right => {
                    snake.body[0].coordinates.col += 1;
                }
                Direction::Up => {
                    snake.body[0].coordinates.row -= 1;
                }
                Direction::Down => {
                    snake.body[0].coordinates.row += 1;
                }
            }

            if check_border(
                &terminal.resolution,
                snake.body[0].coordinates.col,
                snake.body[0].coordinates.row,
            ) || snake.collide_body()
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
                if !move_snake(&event, &mut snake) {
                    break Ok(());
                }
            }

            if !snake.eaten_food(&food) {
                snake.remove_tail(&mut terminal.stdout)?;
            } else {
                self.scores += 1;
                food = Food::new(&terminal.resolution, &snake);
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
