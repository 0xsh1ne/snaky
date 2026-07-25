use crate::Coordinates;
use crate::game::food::Food;
use crossterm::ExecutableCommand;
use crossterm::cursor::MoveTo;
use crossterm::style::Print;
#[derive(Debug, PartialEq)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

#[derive(Debug)]
pub struct Snake {
    pub direction: Direction,
    pub body: Vec<Node>,
}

#[derive(Debug, Copy, Clone)]
pub struct Node {
    pub coordinates: Coordinates,
}

impl Snake {
    pub fn add_head(self: &mut Self) {
        let new_head = self.body[0];
        self.body.insert(0, new_head);
    }

    pub fn print(
        self: &Self,
        stdout: &mut std::io::Stdout,
    ) -> Result<(), Box<dyn std::error::Error>> {
        for part in &self.body {
            stdout.execute(MoveTo(part.coordinates.col, part.coordinates.row))?;
            stdout.execute(Print("@"))?;
        }
        Ok(())
    }
    pub fn remove_tail(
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
    pub fn eaten_food(self: &Self, food: &Food) -> bool {
        self.body[0].coordinates.col == food.coordinates.col
            && self.body[0].coordinates.row == food.coordinates.row
    }
    pub fn collide_body(self: &Self) -> bool {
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
