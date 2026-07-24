use rand::RngExt;

use std::io::{Write, stdout};
use std::time::{Duration, Instant};

use crossterm::ExecutableCommand;
use crossterm::cursor::{Hide, MoveTo, Show};
use crossterm::event;
use crossterm::event::{Event, KeyCode};
use crossterm::style::{Color, Print, SetBackgroundColor, SetForegroundColor};
use crossterm::terminal;
use crossterm::terminal::{Clear, EnterAlternateScreen, LeaveAlternateScreen, SetSize};

struct Resolution {
    cols: u16,
    rows: u16,
}

#[derive(Debug)]
struct Food {
    coordinates: Coordinates,
}
impl Food {
    fn print(self: &Self, stdout: &mut std::io::Stdout) -> Result<(), Box<dyn std::error::Error>> {
        stdout.execute(MoveTo(self.coordinates.col, self.coordinates.row))?;
        stdout.execute(Print("o"))?;
        Ok(())
    }
}

struct Terminal {
    stdout: std::io::Stdout,
    restored: bool,
}

impl Terminal {
    fn new() -> Terminal {
        Terminal {
            stdout: stdout(),
            restored: false,
        }
    }
    fn clear(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.restored {
            return Ok(());
        }
        self.stdout.execute(LeaveAlternateScreen)?;
        self.stdout.execute(Show)?;
        self.stdout.flush()?;
        terminal::disable_raw_mode()?;
        self.restored = true;
        Ok(())
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        if let Err(e) = self.clear() {
            eprintln!("Failed to restore terminal {e}");
        }
    }
}

struct Game {
    scores: u16,
}

impl Game {
    fn over(self: &Self, terminal: &mut Terminal) -> Result<(), Box<dyn std::error::Error>> {
        terminal.clear()?;
        println!("Game Over!");
        println!("Your scores: {}", self.scores);
        Ok(())
    }
}

#[derive(Debug, PartialEq)]
enum Direction {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Debug, Copy, Clone)]
struct Node {
    coordinates: Coordinates,
}

#[derive(Debug, Copy, Clone)]
struct Coordinates {
    col: u16,
    row: u16,
}

#[derive(Debug)]
struct Snake {
    direction: Direction,
    body: Vec<Node>,
}

impl Snake {
    fn add_head(self: &mut Self) {
        let new_head = self.body[0];
        self.body.insert(0, new_head);
    }

    fn print(self: &Self, stdout: &mut std::io::Stdout) -> Result<(), Box<dyn std::error::Error>> {
        for part in &self.body {
            stdout.execute(MoveTo(part.coordinates.col, part.coordinates.row))?;
            stdout.execute(Print("@"))?;
        }
        Ok(())
    }
    fn remove_tail(
        self: &mut Self,
        stdout: &mut std::io::Stdout,
    ) -> Result<(), Box<dyn std::error::Error>> {
        stdout.execute(MoveTo(
            self.body[self.body.len() - 1].coordinates.col,
            self.body[self.body.len() - 1].coordinates.row,
        ))?;
        stdout.execute(Print(" "))?;
        self.body.pop();
        Ok(())
    }
    fn eaten_food(self: &Self, food: &Food) -> bool {
        self.body[0].coordinates.col == food.coordinates.col
            && self.body[0].coordinates.row == food.coordinates.row
    }
    fn collide_body(self: &Self) -> bool {
        for (i, part) in self.body.iter().enumerate() {
            if i == 0 {
                continue;
            }
            if self.body[0].coordinates.row == part.coordinates.row
                && self.body[0].coordinates.col == part.coordinates.col
            {
                return true;
            }
        }
        false
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut terminal = Terminal::new();
    let resolution = Resolution { cols: 20, rows: 10 };

    let mut game = Game { scores: 0 };

    terminal.stdout.execute(Hide)?;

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

    setup_screen(&mut terminal.stdout, &resolution)?;
    draw_border(&mut terminal.stdout, &resolution)?;
    let mut food = generate_food(&resolution, &snake);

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
            &resolution,
            snake.body[0].coordinates.col,
            snake.body[0].coordinates.row,
        ) || snake.collide_body()
        {
            break;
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
                break;
            }
        }

        if !snake.eaten_food(&food) {
            snake.remove_tail(&mut terminal.stdout)?;
        } else {
            game.scores += 1;
            food = generate_food(&resolution, &snake);
            food.print(&mut terminal.stdout)?;
        }
    }
    game.over(&mut terminal)?;
    Ok(())
}

fn setup_screen(
    stdout: &mut std::io::Stdout,
    resolution: &Resolution,
) -> Result<(), Box<dyn std::error::Error>> {
    stdout.execute(Clear(terminal::ClearType::All))?;
    terminal::enable_raw_mode()?;
    stdout.execute(EnterAlternateScreen)?;
    stdout.execute(SetSize(resolution.cols, resolution.rows))?;
    stdout.execute(SetBackgroundColor(Color::Yellow))?;
    stdout.execute(SetForegroundColor(Color::Red))?;
    Ok(())
}

fn draw_border(
    stdout: &mut std::io::Stdout,
    resolution: &Resolution,
) -> Result<(), Box<dyn std::error::Error>> {
    stdout.execute(MoveTo(0, 0))?; // col, row
    for i in 0..resolution.cols {
        for j in 0..resolution.rows {
            stdout.execute(MoveTo(i, j))?;
            if check_border(&resolution, i, j) {
                stdout.execute(Print("#"))?;
            } else {
                stdout.execute(Print(" "))?;
            }
        }
    }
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

fn generate_food(resolution: &Resolution, snake: &Snake) -> Food {
    let mut col = rand::rng().random_range(0..resolution.cols - 1);
    let mut row = rand::rng().random_range(0..resolution.rows - 1);
    loop {
        if collide_snake(col, row, &snake) == false && check_border(resolution, col, row) == false {
            break;
        }
        col = rand::rng().random_range(0..resolution.cols - 1);
        row = rand::rng().random_range(0..resolution.rows - 1);
    }
    Food {
        coordinates: Coordinates { col: col, row: row },
    }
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
