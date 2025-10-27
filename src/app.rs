use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent},
    execute,
    terminal::{self, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io;
use std::time::Duration;

use crate::grid::Grid;
use crate::patterns::Pattern;
use crate::renderer::Renderer;

pub struct App {
    grid: Grid,
    renderer: Renderer,
    paused: bool,
    generation: usize,
    terminal_height: u16,
}

impl App {
    pub fn new() -> io::Result<Self> {
        let (width, height) = terminal::size()?;
        // Use half-blocks to double vertical resolution - 1 character per cell horizontally
        let width = (width as usize).saturating_sub(2);
        // Multiply height by 2 since we pack 2 rows per terminal row with half-blocks
        let height_cells = (height as usize).saturating_sub(5) * 2;

        let mut grid = Grid::new(width, height_cells);
        grid.randomize(0.3);

        Ok(App {
            grid,
            renderer: Renderer::new(),
            paused: false,
            generation: 0,
            terminal_height: height - 4,
        })
    }

    pub fn run(&mut self) -> io::Result<()> {
        self.setup_terminal()?;

        loop {
            self.render()?;

            if !self.paused {
                self.grid.step();
                self.generation += 1;
            }

            if self.handle_input()? {
                break;
            }
        }

        self.cleanup_terminal()?;
        Ok(())
    }

    fn setup_terminal(&self) -> io::Result<()> {
        terminal::enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(
            stdout,
            EnterAlternateScreen,
            terminal::Clear(ClearType::All),
            cursor::Hide
        )?;
        Ok(())
    }

    fn cleanup_terminal(&self) -> io::Result<()> {
        let mut stdout = io::stdout();
        execute!(stdout, LeaveAlternateScreen, cursor::Show)?;
        terminal::disable_raw_mode()?;
        Ok(())
    }

    fn render(&self) -> io::Result<()> {
        self.renderer.render(&self.grid)?;
        self.renderer.render_status(
            self.generation,
            self.grid.count_alive(),
            self.paused,
            self.terminal_height,
        )?;
        Ok(())
    }

    fn handle_input(&mut self) -> io::Result<bool> {
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(KeyEvent { code, .. }) = event::read()? {
                match code {
                    KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => return Ok(true),
                    KeyCode::Char(' ') => self.paused = !self.paused,
                    KeyCode::Char('r') | KeyCode::Char('R') => {
                        self.grid.randomize(0.3);
                        self.generation = 0;
                    }
                    KeyCode::Char('c') | KeyCode::Char('C') => {
                        self.grid.clear();
                        self.generation = 0;
                    }
                    KeyCode::Char('1') => {
                        self.grid.set_pattern(Pattern::Glider);
                        self.generation = 0;
                    }
                    KeyCode::Char('2') => {
                        self.grid.set_pattern(Pattern::Blinker);
                        self.generation = 0;
                    }
                    KeyCode::Char('3') => {
                        self.grid.set_pattern(Pattern::Toad);
                        self.generation = 0;
                    }
                    KeyCode::Char('4') => {
                        self.grid.set_pattern(Pattern::Beacon);
                        self.generation = 0;
                    }
                    KeyCode::Char('5') => {
                        self.grid.set_pattern(Pattern::Pulsar);
                        self.generation = 0;
                    }
                    _ => {}
                }
            }
        }
        Ok(false)
    }
}
