use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent},
    execute,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use rand::Rng;
use std::io::{self, Write};
use std::time::Duration;

#[derive(Clone)]
struct Grid {
    width: usize,
    height: usize,
    cells: Vec<Vec<bool>>,
}

impl Grid {
    fn new(width: usize, height: usize) -> Self {
        Grid {
            width,
            height,
            cells: vec![vec![false; width]; height],
        }
    }

    fn randomize(&mut self, density: f64) {
        let mut rng = rand::thread_rng();
        for row in 0..self.height {
            for col in 0..self.width {
                self.cells[row][col] = rng.gen_bool(density);
            }
        }
    }

    fn set_pattern(&mut self, pattern: Pattern) {
        self.clear();
        let start_row = self.height / 2;
        let start_col = self.width / 2;

        let coords = match pattern {
            Pattern::Glider => vec![(0, 1), (1, 2), (2, 0), (2, 1), (2, 2)],
            Pattern::Blinker => vec![(0, 0), (0, 1), (0, 2)],
            Pattern::Toad => vec![(0, 1), (0, 2), (0, 3), (1, 0), (1, 1), (1, 2)],
            Pattern::Beacon => vec![(0, 0), (0, 1), (1, 0), (2, 3), (3, 2), (3, 3)],
            Pattern::Pulsar => {
                let mut coords = Vec::new();
                let offsets = [
                    (-6, -4), (-6, -3), (-6, -2), (-6, 2), (-6, 3), (-6, 4),
                    (-4, -6), (-4, -1), (-4, 1), (-4, 6),
                    (-3, -6), (-3, -1), (-3, 1), (-3, 6),
                    (-2, -6), (-2, -1), (-2, 1), (-2, 6),
                    (-1, -4), (-1, -3), (-1, -2), (-1, 2), (-1, 3), (-1, 4),
                    (1, -4), (1, -3), (1, -2), (1, 2), (1, 3), (1, 4),
                    (2, -6), (2, -1), (2, 1), (2, 6),
                    (3, -6), (3, -1), (3, 1), (3, 6),
                    (4, -6), (4, -1), (4, 1), (4, 6),
                    (6, -4), (6, -3), (6, -2), (6, 2), (6, 3), (6, 4),
                ];
                for (dr, dc) in offsets {
                    coords.push((dr, dc));
                }
                coords
            }
        };

        for (dr, dc) in coords {
            let row = (start_row as isize + dr) as usize;
            let col = (start_col as isize + dc) as usize;
            if row < self.height && col < self.width {
                self.cells[row][col] = true;
            }
        }
    }

    fn clear(&mut self) {
        for row in 0..self.height {
            for col in 0..self.width {
                self.cells[row][col] = false;
            }
        }
    }

    fn count_neighbors(&self, row: usize, col: usize) -> usize {
        let mut count = 0;
        for dr in -1..=1 {
            for dc in -1..=1 {
                if dr == 0 && dc == 0 {
                    continue;
                }
                let new_row = row as isize + dr;
                let new_col = col as isize + dc;

                if new_row >= 0
                    && new_row < self.height as isize
                    && new_col >= 0
                    && new_col < self.width as isize
                {
                    if self.cells[new_row as usize][new_col as usize] {
                        count += 1;
                    }
                }
            }
        }
        count
    }

    fn step(&mut self) {
        let mut new_cells = self.cells.clone();

        for row in 0..self.height {
            for col in 0..self.width {
                let neighbors = self.count_neighbors(row, col);
                let cell = self.cells[row][col];

                new_cells[row][col] = match (cell, neighbors) {
                    (true, 2) | (true, 3) => true,
                    (false, 3) => true,
                    _ => false,
                };
            }
        }

        self.cells = new_cells;
    }

    fn render(&self) -> io::Result<()> {
        let mut stdout = io::stdout();

        // Use half-block characters to double vertical resolution
        // Each terminal row represents 2 grid rows
        for terminal_row in 0..(self.height + 1) / 2 {
            execute!(stdout, cursor::MoveTo(0, terminal_row as u16))?;

            let mut line = String::with_capacity(self.width * 2);
            let upper_row_idx = terminal_row * 2;
            let lower_row_idx = terminal_row * 2 + 1;

            for col in 0..self.width {
                let upper = if upper_row_idx < self.height {
                    self.cells[upper_row_idx][col]
                } else {
                    false
                };
                let lower = if lower_row_idx < self.height {
                    self.cells[lower_row_idx][col]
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

    fn count_alive(&self) -> usize {
        self.cells
            .iter()
            .flatten()
            .filter(|&&cell| cell)
            .count()
    }
}

enum Pattern {
    Glider,
    Blinker,
    Toad,
    Beacon,
    Pulsar,
}

fn main() -> io::Result<()> {
    let (width, height) = terminal::size()?;
    // Use half-blocks to double vertical resolution - 1 character per cell horizontally
    let width = (width as usize).saturating_sub(2);
    // Multiply height by 2 since we pack 2 rows per terminal row with half-blocks
    let height = (height as usize).saturating_sub(5) * 2;

    let mut grid = Grid::new(width, height);
    grid.randomize(0.3);

    terminal::enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(
        stdout,
        EnterAlternateScreen,
        terminal::Clear(ClearType::All),
        cursor::Hide
    )?;

    let mut paused = false;
    let mut generation = 0;

    loop {
        grid.render()?;

        execute!(stdout, cursor::MoveTo(0, height as u16 + 1))?;
        execute!(
            stdout,
            Print(format!(
                "Generation: {} | Alive: {} | {} | [Space] Pause | [R] Random | [C] Clear | [1-5] Patterns | [Q] Quit",
                generation,
                grid.count_alive(),
                if paused { "PAUSED" } else { "Running" }
            ))
        )?;
        stdout.flush()?;

        if !paused {
            grid.step();
            generation += 1;
        }

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(KeyEvent { code, .. }) = event::read()? {
                match code {
                    KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => break,
                    KeyCode::Char(' ') => paused = !paused,
                    KeyCode::Char('r') | KeyCode::Char('R') => {
                        grid.randomize(0.3);
                        generation = 0;
                    }
                    KeyCode::Char('c') | KeyCode::Char('C') => {
                        grid.clear();
                        generation = 0;
                    }
                    KeyCode::Char('1') => {
                        grid.set_pattern(Pattern::Glider);
                        generation = 0;
                    }
                    KeyCode::Char('2') => {
                        grid.set_pattern(Pattern::Blinker);
                        generation = 0;
                    }
                    KeyCode::Char('3') => {
                        grid.set_pattern(Pattern::Toad);
                        generation = 0;
                    }
                    KeyCode::Char('4') => {
                        grid.set_pattern(Pattern::Beacon);
                        generation = 0;
                    }
                    KeyCode::Char('5') => {
                        grid.set_pattern(Pattern::Pulsar);
                        generation = 0;
                    }
                    _ => {}
                }
            }
        }
    }

    execute!(stdout, LeaveAlternateScreen, cursor::Show)?;
    terminal::disable_raw_mode()?;

    Ok(())
}
