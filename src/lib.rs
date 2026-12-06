pub mod template;

// Use this file to add helper functions and additional modules.

pub fn count<T>(input: Vec<T>) -> std::collections::HashMap<T, u64> where T: Eq, T: std::hash::Hash {
    use std::collections::HashMap;

    let mut counts: HashMap<T, u64> = HashMap::new();

    for num in input {
        let count = counts.entry(num).or_insert(0);
        *count += 1;
    }

    counts
}

pub enum Direction {
    Up,
    Down,
    Left,
    Right
}

impl Direction {
    // row, col
    pub fn as_coords(&self) -> (isize, isize) {
        match self {
            Self::Up => (-1, 0),
            Self::Down => (1, 0),
            Self::Left => (0, -1),
            Self::Right => (0, 1),
        }
    }

    pub fn row(&self) -> isize {
        self.as_coords().0
    }

    pub fn col(&self) -> isize {
        self.as_coords().1
    }

    pub fn turn_clockwise(&self) -> Self {
        match self {
            Self::Up => Self::Right,
            Self::Right => Self::Down,
            Self::Down => Self::Left,
            Self::Left => Self::Up,
        }
    }

    pub fn turn_anticlockwise(&self) -> Self {
        match self {
            Self::Right => Self::Up,
            Self::Up => Self::Left,
            Self::Left => Self::Down,
            Self::Down => Self::Right,
        }
    }
}