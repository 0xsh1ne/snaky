use crate::Coordinates;
use crate::check_border;
use crate::collide_snake;
use crate::game::snake::Snake;
use crate::terminal::Resolution;
use crossterm::ExecutableCommand;
use crossterm::cursor::MoveTo;
use crossterm::style::Print;
use rand::RngExt;
#[derive(Debug)]
pub struct Food {
    pub coordinates: Coordinates,
}

impl Food {
    pub fn new(resolution: &Resolution, snake: &Snake) -> Food {
        let mut col = rand::rng().random_range(0..resolution.cols - 1);
        let mut row = rand::rng().random_range(0..resolution.rows - 1);
        loop {
            if collide_snake(col, row, &snake) == false
                && check_border(resolution, col, row) == false
            {
                break;
            }
            col = rand::rng().random_range(0..resolution.cols - 1);
            row = rand::rng().random_range(0..resolution.rows - 1);
        }
        Self {
            coordinates: Coordinates { col: col, row: row },
        }
    }

    pub fn print(&self, stdout: &mut std::io::Stdout) -> Result<(), Box<dyn std::error::Error>> {
        stdout.execute(MoveTo(self.coordinates.col, self.coordinates.row))?;
        stdout.execute(Print("o"))?;
        Ok(())
    }
}
