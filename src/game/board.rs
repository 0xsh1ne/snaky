mod border;
mod field;
use crate::terminal::Terminal;
use border::Border;
use field::Field;

pub struct Board {
    pub field: Field,
    pub border: Border,
}

impl Board {
    pub fn new() -> Board {
        Board {
            field: Field::new(),
            border: Border::new(),
        }
    }
    pub fn draw(&self, mut terminal: &mut Terminal) -> Result<(), Box<dyn std::error::Error>> {
        self.field.draw(&mut terminal)?;
        self.border.draw(&mut terminal)?;
        Ok(())
    }
}
