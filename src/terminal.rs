use crate::check_border;
use crossterm::ExecutableCommand;
use crossterm::cursor::{Hide, MoveTo, Show};
use crossterm::style::{Color, Print, SetBackgroundColor, SetForegroundColor};
use crossterm::terminal as ct_terminal;
use crossterm::terminal::{Clear, EnterAlternateScreen, LeaveAlternateScreen, SetSize};
use std::io::{Write, stdout};

pub struct Terminal {
    pub stdout: std::io::Stdout,
    pub restored: bool,
    pub resolution: Resolution,
}

pub struct Resolution {
    pub cols: u16,
    pub rows: u16,
}

impl Terminal {
    pub fn new(cols: u16, rows: u16) -> Terminal {
        Terminal {
            stdout: stdout(),
            restored: false,
            resolution: Resolution { cols, rows },
        }
    }
    pub fn clear(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if self.restored {
            return Ok(());
        }
        self.stdout.execute(LeaveAlternateScreen)?;
        self.stdout.execute(Show)?;
        self.stdout.flush()?;
        ct_terminal::disable_raw_mode()?;
        self.restored = true;
        Ok(())
    }
    pub fn setup_screen(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.stdout.execute(Hide)?;
        self.stdout.execute(Clear(ct_terminal::ClearType::All))?;
        ct_terminal::enable_raw_mode()?;
        self.stdout.execute(EnterAlternateScreen)?;
        self.stdout
            .execute(SetSize(self.resolution.cols, self.resolution.rows))?;
        self.stdout.execute(SetBackgroundColor(Color::Yellow))?;
        self.stdout.execute(SetForegroundColor(Color::Red))?;
        Ok(())
    }
    pub fn draw_border(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.stdout.execute(MoveTo(0, 0))?; // col, row
        for i in 0..self.resolution.cols {
            for j in 0..self.resolution.rows {
                self.stdout.execute(MoveTo(i, j))?;
                if check_border(&self.resolution, i, j) {
                    self.stdout.execute(Print("#"))?;
                } else {
                    self.stdout.execute(Print(" "))?;
                }
            }
        }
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
