use crate::position::Position;
use crossterm::ExecutableCommand;
use crossterm::cursor::MoveTo;
use crossterm::style::Print;

#[derive(Debug)]
pub struct Food {
    pub position: Position,
}

impl Food {
    pub fn new(position: Position) -> Self {
        Self { position: position }
    }
    pub fn print(&self, stdout: &mut std::io::Stdout) -> Result<(), Box<dyn std::error::Error>> {
        stdout.execute(MoveTo(self.position.col, self.position.row))?;
        stdout.execute(Print("o"))?;
        Ok(())
    }
}
