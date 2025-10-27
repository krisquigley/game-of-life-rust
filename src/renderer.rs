use crossterm::{
    cursor, execute,
    style::{Color, Print, ResetColor, SetForegroundColor},
};
use std::io::{self, Write};

use crate::grid::Grid;

pub struct Renderer;

impl Renderer {
    pub fn new() -> Self {
        Renderer
    }

    /// Renders the grid using half-block characters for high resolution
    pub fn render(&self, grid: &Grid) -> io::Result<()> {
        let mut stdout = io::stdout();

        // Use half-block characters to double vertical resolution
        // Each terminal row represents 2 grid rows
        for terminal_row in 0..(grid.height + 1) / 2 {
            execute!(stdout, cursor::MoveTo(0, terminal_row as u16))?;

            let mut line = String::with_capacity(grid.width);
            let upper_row_idx = terminal_row * 2;
            let lower_row_idx = terminal_row * 2 + 1;

            for col in 0..grid.width {
                let upper = if upper_row_idx < grid.height {
                    grid.cells[upper_row_idx][col]
                } else {
                    false
                };
                let lower = if lower_row_idx < grid.height {
                    grid.cells[lower_row_idx][col]
                } else {
                    false
                };

                // Choose character based on which cells are alive
                let char = match (upper, lower) {
                    (true, true) => "█",   // Both alive: full block
                    (true, false) => "▀",  // Upper alive: upper half block
                    (false, true) => "▄",  // Lower alive: lower half block
                    (false, false) => " ", // Neither alive: space
                };
                line.push_str(char);
            }

            execute!(
                stdout,
                SetForegroundColor(Color::Green),
                Print(line),
                ResetColor
            )?;
        }

        stdout.flush()?;
        Ok(())
    }

    /// Renders the status bar with game information
    pub fn render_status(&self, generation: usize, alive: usize, paused: bool, height: u16) -> io::Result<()> {
        let mut stdout = io::stdout();
        execute!(stdout, cursor::MoveTo(0, height))?;
        execute!(
            stdout,
            Print(format!(
                "Generation: {} | Alive: {} | {} | [Space] Pause | [R] Random | [C] Clear | [1-5] Patterns | [Q] Quit",
                generation,
                alive,
                if paused { "PAUSED" } else { "Running" }
            ))
        )?;
        stdout.flush()?;
        Ok(())
    }
}
