use crate::terminal::Terminal;
use crossterm::ExecutableCommand;
use crossterm::cursor::MoveTo;
use crossterm::style::{Color, Print, SetBackgroundColor, SetForegroundColor};
use crossterm::terminal::SetSize;

pub struct Field {}
impl Field {
    pub fn new() -> Field {
        Field {}
    }
    pub fn draw(&self, terminal: &mut Terminal) -> Result<(), Box<dyn std::error::Error>> {
        terminal
            .stdout
            .execute(SetSize(terminal.resolution.cols, terminal.resolution.rows))?;
        terminal.stdout.execute(SetBackgroundColor(Color::Yellow))?;
        terminal.stdout.execute(SetForegroundColor(Color::Red))?;
        terminal.stdout.execute(MoveTo(0, 0))?; // col, row
        for i in 1..terminal.resolution.cols - 1 {
            for j in 1..terminal.resolution.rows - 1 {
                terminal.stdout.execute(MoveTo(i, j))?;
                terminal.stdout.execute(Print(" "))?;
            }
        }
        Ok(())
    }
}
