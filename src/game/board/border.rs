use crate::Terminal;
use crate::terminal::Resolution;
use crossterm::ExecutableCommand;
use crossterm::cursor::MoveTo;
use crossterm::style::Print;

pub struct Border {}

impl Border {
    pub fn new() -> Border {
        Border {}
    }
    pub fn check(&self, resolution: &Resolution, current_col: u16, current_row: u16) -> bool {
        if current_col == 0
            || current_col == resolution.cols - 1
            || current_row == 0
            || current_row == resolution.rows - 1
        {
            return true;
        }
        false
    }
    pub fn draw(&self, terminal: &mut Terminal) -> Result<(), Box<dyn std::error::Error>> {
        terminal.stdout.execute(MoveTo(0, 0))?; // col, row
        for i in 0..terminal.resolution.cols {
            for j in 0..terminal.resolution.rows {
                terminal.stdout.execute(MoveTo(i, j))?;
                if self.check(&terminal.resolution, i, j) {
                    terminal.stdout.execute(Print("#"))?;
                }
            }
        }
        Ok(())
    }
}
