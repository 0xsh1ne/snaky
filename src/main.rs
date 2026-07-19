use rand::RngExt;
use std::thread;
use std::time::{Duration, Instant};
use crossterm::terminal::{
    Clear,
    EnterAlternateScreen,
    LeaveAlternateScreen,
    SetSize,
};

use crossterm::cursor::{
//    MoveDown,
//    MoveUp,
    MoveTo
};


use crossterm::terminal;
use crossterm::{
    ExecutableCommand,
};
use std::io::{
    stdout,
    Write,
};
use crossterm::style::{
  SetBackgroundColor,
  SetForegroundColor,
  Print,
  Color,
};

use crossterm::event::{
    Event,
    KeyCode,
};
use crossterm::event;

struct Resolution {
    cols: u16,
    rows: u16,
}

#[derive(Debug)]
struct Food { // Maybe fix coordinates (Add structure)
    col: u16,
    row: u16,
}
impl Food {
    fn print(self: &Self, stdout: &mut std::io::Stdout) -> Result<(), Box<dyn std::error::Error>> {
        stdout.execute(MoveTo(self.col,self.row))?;
        stdout.execute(Print("o"))?;
        Ok(())
    }
}

struct Game {
    is_over: bool,
    scores: u16,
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
    fn add_head(self: &mut Self, stdout: &mut std::io::Stdout) -> Result<(), Box<dyn std::error::Error>>{
        let new_head = &[self.body[0]];
        self.body.splice(0..0,new_head.iter().cloned());
        Ok(())
    }

    fn print(self: &Self, stdout: &mut std::io::Stdout, resolution: &Resolution) -> Result<(), Box<dyn std::error::Error>>{
        for part in &self.body {
            stdout.execute(MoveTo(part.coordinates.col,part.coordinates.row))?;
            stdout.execute(Print("@"))?;
        }
        Ok(())
    }
    fn remove_tail(self: &mut Self, stdout: &mut std::io::Stdout) -> Result<(), Box<dyn std::error::Error>>{
        stdout.execute(MoveTo(self.body[self.body.len()-1].coordinates.col,self.body[self.body.len()-1].coordinates.row))?;
        stdout.execute(Print(" "))?;
        self.body.pop();
        Ok(())
    }
    fn eaten_food(self: &Self, food: &Food) -> bool {
        self.body[0].coordinates.col == food.col && self.body[0].coordinates.row == food.row
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>>{
    
    let mut stdout = stdout();
    let resolution= Resolution{
        cols: 20,
        rows: 10,
    };

    let mut game_settings = Game{
        is_over: false,
        scores: 0,
    };

    let mut col = 5;

    let mut snake = Snake {
        direction: Direction::Right, // moves to right by default
        body: vec![
            Node {
                coordinates: Coordinates {
                    row: 5,
                    col: 5,
                },
            },
            Node {
                coordinates: Coordinates {
                    row: 5,
                    col: 4,
                },
            },
            Node {
                coordinates: Coordinates {
                    row: 5,
                    col: 3,
                },
            },
        ],
    };

    setup_screen(&mut stdout, &resolution)?;
    draw_border(&mut stdout, &resolution)?;
    let mut food = generate_food(&resolution, &snake);

    food.print(&mut stdout);

    while !game_settings.is_over {
        match snake.direction {
            Direction::Left => {
                snake.body[0].coordinates.col -= 1;
            },
            Direction::Right => {
                snake.body[0].coordinates.col += 1;
            },
            Direction::Up => {
                snake.body[0].coordinates.row -= 1;
            },
            Direction::Down => {
                snake.body[0].coordinates.row += 1;
            },
        }

        if check_border(&resolution, snake.body[0].coordinates.col, snake.body[0].coordinates.row) {
            break;
        }

        snake.print(&mut stdout,&resolution);

        let mut last_event = None;
        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(500){
            if event::poll(Duration::from_millis(10))? {
                last_event = Some(event::read()?);
            }
        }

        if let Some(event) = last_event {
            move_snake(&event, &mut snake);
        }
        
        if !snake.eaten_food(&food) {
            snake.remove_tail(&mut stdout);
        } else {
            game_settings.scores += 1;
            food = generate_food(&resolution, &snake);
            food.print(&mut stdout);
        }
        snake.add_head(&mut stdout);
    }

    revert_screen(&mut stdout)?;
    println!("Game Over!");
    println!("Your scores: {}", game_settings.scores);
    Ok(())
}

fn setup_screen(stdout: &mut std::io::Stdout, resolution: &Resolution) -> Result<(), Box<dyn std::error::Error>>{
    stdout.execute(Clear(terminal::ClearType::All))?;
    terminal::enable_raw_mode()?;
    stdout.execute(EnterAlternateScreen)?;
    stdout.execute(SetSize(resolution.cols, resolution.rows))?;
    stdout.execute(SetBackgroundColor(Color::Yellow))?;
    stdout.execute(SetForegroundColor(Color::Red))?;
    Ok(())
}
fn revert_screen(stdout: &mut std::io::Stdout) -> Result<(), Box<dyn std::error::Error>> {
    stdout.execute(LeaveAlternateScreen)?;
    stdout.flush()?;
    terminal::disable_raw_mode()?;
    Ok(())
}

fn draw_border(stdout: &mut std::io::Stdout, resolution: &Resolution) -> Result<(), Box<dyn std::error::Error>> {
    stdout.execute(MoveTo(0,0))?; // col, row
    for i in 0..resolution.cols {
        for j in 0..resolution.rows {
            stdout.execute(MoveTo(i,j))?;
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
    if  current_col == 0 || current_col == resolution.cols - 1 ||
        current_row == 0 || current_row == resolution.rows - 1 {
        return true;
    }
    false
}


fn move_snake(event: &event::Event, snake: &mut Snake){
    if let Event::Key(key_event) = event {
        match key_event.code {
            KeyCode::Up => {
                if snake.direction != Direction::Down {
                    snake.direction = Direction::Up;
                }
            },
            KeyCode::Down => {
                if snake.direction != Direction::Up{
                    snake.direction = Direction::Down;
                }
            },
            KeyCode::Left=> {
                if snake.direction != Direction::Right{
                    snake.direction = Direction::Left;
                }
            },
            KeyCode::Right=> {
                if snake.direction != Direction::Left{
                    snake.direction = Direction::Right;
                }
            },
            _ => todo!(),
        }
    }
}

fn generate_food(resolution: &Resolution, snake: &Snake) -> Food {
    let mut col = rand::rng().random_range(0..resolution.cols-1);
    let mut row = rand::rng().random_range(0..resolution.rows-1);
    loop {
        if collide_snake(col, row, &snake) == false && check_border(resolution, col, row) == false{
           break
        }
        col = rand::rng().random_range(0..resolution.cols-1);
        row = rand::rng().random_range(0..resolution.rows-1);
    }
    Food {
        col: col,
        row: row,
    }
}

fn collide_snake(col: u16, row: u16, snake: &Snake) -> bool {
    let mut is_collide: bool = false;
    for part in &snake.body {
        if col == part.coordinates.col && row == part.coordinates.row  {
            is_collide = true;
            break;
        }
    }
    return is_collide;
}
