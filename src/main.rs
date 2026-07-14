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
#[derive(Debug)]
struct Coordinates {
    col: u16,
    row: u16,
}
#[derive(Debug)]
struct Snake {
    direction: Direction,
    coordinates: Coordinates,
}

fn main() -> Result<(), Box<dyn std::error::Error>>{
    
    let mut stdout = stdout();
    let resolution= Resolution{
        cols: 20,
        rows: 10,
    };

    let game_settings = Game{
        is_over: false,
        scores: 0,
    };

    let mut col = 5;

    let mut snake = Snake {
        direction: Direction::Right, // moves to right by default
        coordinates: Coordinates {
            row: 5,
            col: 5,
        },
    };

    setup_screen(&mut stdout, &resolution)?;
    draw_border(&mut stdout, &resolution)?;

    while !game_settings.is_over {
        let prev = snake.coordinates;

        match snake.direction {
            Direction::Left => {
                snake.coordinates.col -= 1;
            },
            Direction::Right => {
                snake.coordinates.col += 1;
            },
            Direction::Up => {
                snake.coordinates.row -= 1;
            },
            Direction::Down => {
                snake.coordinates.row += 1;
            },
        }

        if check_border(&resolution, snake.coordinates.col, snake.coordinates.row) {
            break;
        }

        stdout.execute(MoveTo(snake.coordinates.col,snake.coordinates.row))?;
        stdout.execute(Print("@"))?;

        let mut last_event = None;
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(1){
            if event::poll(Duration::from_millis(10))? {
                last_event = Some(event::read()?);
            }
        }

        if let Some(event) = last_event {
            move_snake(&event, &mut snake);
        }
        
        
        // clear previous snake place
        stdout.execute(MoveTo(snake.coordinates.col,snake.coordinates.row))?;
        stdout.execute(Print(" "))?;
    }

    revert_screen(&mut stdout)?;
    println!("Game Over!");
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
