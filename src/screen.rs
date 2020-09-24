use std::fmt;

pub struct Screen {
    grid: Vec<Vec<bool>>,
}

impl Screen {
    pub fn new(x: usize, y: usize) -> Self {
        let mut grid: Vec<Vec<bool>> = Vec::with_capacity(x);
        for _ in 0..x {
            let mut col = Vec::with_capacity(y);
            for _ in 0..y {
                col.push(false);
            }
            grid.push(col);
        }
        Screen { grid }
    }

    pub fn x(&self) -> usize {
        self.grid.len()
    }

    pub fn y(&self) -> usize {
        self.grid[0].len()
    }

    pub fn get(&self, x: usize, y: usize) -> bool {
        self.grid[x][y]
    }

    pub fn set(&mut self, x: usize, y: usize, val: bool) {
        self.grid[x][y] = val;
    }
}

impl fmt::Display for Screen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for y in 0..self.y() {
            for x in 0..self.x() {
                write!(f, "{}", if self.get(x, y) { '@' } else { '_' })?;
            }
            write!(f, "\n")?;
        }
        Ok(())
    }
}
