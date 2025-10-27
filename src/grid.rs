use rand::Rng;

use crate::patterns::Pattern;

#[derive(Clone)]
pub struct Grid {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<Vec<bool>>,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        Grid {
            width,
            height,
            cells: vec![vec![false; width]; height],
        }
    }

    pub fn randomize(&mut self, density: f64) {
        let mut rng = rand::thread_rng();
        for row in 0..self.height {
            for col in 0..self.width {
                self.cells[row][col] = rng.gen_bool(density);
            }
        }
    }

    pub fn set_pattern(&mut self, pattern: Pattern) {
        self.clear();
        let start_row = self.height / 2;
        let start_col = self.width / 2;

        let coords = pattern.get_coords();

        for (dr, dc) in coords {
            let row = (start_row as isize + dr) as usize;
            let col = (start_col as isize + dc) as usize;
            if row < self.height && col < self.width {
                self.cells[row][col] = true;
            }
        }
    }

    pub fn clear(&mut self) {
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

    pub fn step(&mut self) {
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

    pub fn count_alive(&self) -> usize {
        self.cells
            .iter()
            .flatten()
            .filter(|&&cell| cell)
            .count()
    }
}
