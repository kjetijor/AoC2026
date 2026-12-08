use std::io::{BufRead, BufReader};

#[derive(Debug, PartialEq)]
pub struct Grid {
    pub cells: Vec<bool>,
    pub dimension: usize,
}

#[derive(Debug, PartialEq)]
pub enum GridError {
    IOError(String),
    InvalidCharacter(char),
    Size,
}

impl From<std::io::Error> for GridError {
    fn from(value: std::io::Error) -> Self {
        Self::IOError(value.to_string())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Vector(i64, i64);

impl Vector {
    fn rotate_clockwise(&self) -> Self {
        Vector(self.1, -self.0)
    }
    fn rotate_counter_clockwise(&self) -> Self {
        Vector(-self.1, self.0)
    }
    #[allow(unused)]
    fn add(&self, other: Vector) -> Vector {
        Vector(self.0 + other.0, self.1 + other.1)
    }
    fn from_points(i: (i64, i64), j: (i64, i64)) -> Self {
        let x = j.0 - i.0;
        let y = j.1 - i.1;
        Self(x, y)
    }
}

impl Grid {
    fn tree_at(&self, x: usize, y: usize) -> Option<&bool> {
        self.cells.get(x + y * self.dimension)
    }
    // is it a square of trees with size square_size starting at x,y
    pub fn square_at(&self, x: usize, y: usize, square_size: usize) -> Option<bool> {
        assert!(square_size > 1);
        let stride = square_size - 1;
        assert!(stride + x < self.dimension);
        assert!(stride + y < self.dimension);
        let mut trees = 0;
        for maybe_tree in [
            self.tree_at(x, y),
            self.tree_at(x, y + stride),
            self.tree_at(x + stride, y),
            self.tree_at(x + stride, y + stride),
        ] {
            if let Some(&is_tree) = maybe_tree {
                if is_tree {
                    trees += 1;
                }
            } else {
                return None;
            }
        }
        Some(trees == 4)
    }
    pub fn count_squares(&self) -> usize {
        let mut squares = 0;
        for x in 0..self.dimension - 1 {
            for y in 0..self.dimension - 1 {
                let maxwidth = self.dimension - std::cmp::max(x, y);
                for square_size in 2..maxwidth + 1 {
                    if self.square_at(x, y, square_size).unwrap() {
                        squares += 1;
                    }
                }
            }
        }
        squares
    }
    pub fn count_all_squares(&self) -> usize {
        let mut trees: Vec<(i64, i64)> = Vec::new();
        // for every pair of points, expand to possible square(s), divide by 4 as everything will be counted once per
        // corner
        for x in 0..self.dimension {
            for y in 0..self.dimension {
                if let Some(&tree) = self.tree_at(x, y)
                    && tree
                {
                    trees.push((x.try_into().unwrap(), y.try_into().unwrap()))
                }
            }
        }
        let mut squares = 0;
        for i in 0..trees.len() {
            for j in i..trees.len() {
                if i == j {
                    continue;
                }
                let pos_i = trees[i];
                let pos_j = trees[j];
                let ij = Vector::from_points(pos_i, pos_j);
                let ij_rotate_cw = ij.rotate_clockwise();
                let ji = Vector::from_points(pos_j, pos_i);
                let ji_rotate_ccw = ji.rotate_counter_clockwise();
                let pos_k = (pos_i.0 + ij_rotate_cw.0, pos_i.1 + ij_rotate_cw.1);
                let pos_l = (pos_j.0 + ji_rotate_ccw.0, pos_j.1 + ji_rotate_ccw.1);
                let mut valid = true;
                for val in [pos_k.0, pos_k.1, pos_l.0, pos_l.1] {
                    if val < 0 || val >= self.dimension as i64 {
                        valid = false;
                        break;
                    }
                }
                if valid
                    && let (Some(&tree_k), Some(&tree_l)) = (
                        self.tree_at(pos_k.0 as usize, pos_k.1 as usize),
                        self.tree_at(pos_l.0 as usize, pos_l.1 as usize),
                    )
                    && tree_l
                    && tree_k
                {
                    squares += 1;
                }
            }
        }
        squares / 2
    }
    pub fn read_from<T: std::io::Read>(rdr: T) -> Result<Grid, GridError> {
        let br = BufReader::new(rdr);
        let lines = br
            .lines()
            .collect::<std::io::Result<Vec<String>>>()?
            .iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect::<Vec<String>>();
        let mut cells = Vec::new();
        let dimension = lines.len();
        if dimension == 0 {
            return Err(GridError::Size);
        }
        for l in &lines {
            if dimension != l.len() {
                return Err(GridError::Size);
            }
            for c in l.chars() {
                if c == '#' {
                    cells.push(true);
                } else if c == '.' {
                    cells.push(false);
                } else {
                    return Err(GridError::InvalidCharacter(c));
                }
            }
        }
        Ok(Grid { cells, dimension })
    }
}

#[cfg(test)]
mod test {
    use super::{Grid, GridError};
    use crate::load_test_data;
    use serde::Deserialize;

    #[derive(Deserialize, Debug)]
    struct GridTestEntry {
        name: String,
        expected: usize,
        grids: Vec<String>,
    }

    #[derive(Deserialize, Debug)]
    struct GridTestData(Vec<GridTestEntry>);

    impl GridTestData {
        fn iter_grids(&self, count: impl Fn(&Grid) -> usize) {
            for entry in &self.0 {
                for (n, grid) in entry.grids.iter().enumerate() {
                    let grid = Grid::read_from(grid.as_bytes());
                    assert!(grid.is_ok(), "failed to read grid {} for {}", n, entry.name);
                    let grid = grid.unwrap();
                    let square_count = count(&grid);
                    assert_eq!(
                        square_count, entry.expected,
                        "count squares for entry {} in {}, got {}, expected {}",
                        n, entry.name, square_count, entry.expected
                    );
                }
            }
        }
    }

    #[test]
    fn test_grids() {
        assert_eq!(
            Grid::read_from("##\n##\n".as_bytes()),
            Ok(Grid {
                cells: vec![true, true, true, true],
                dimension: 2
            })
        );
        assert_eq!(
            Grid::read_from("#.#\n...\n#.#".as_bytes()),
            Ok(Grid {
                cells: vec![true, false, true, false, false, false, true, false, true],
                dimension: 3
            })
        );
    }
    #[test]
    fn test_grid_failures() {
        assert_eq!(
            Grid::read_from("#!\n##\n".as_bytes()),
            Err(GridError::InvalidCharacter('!'))
        );
        assert_eq!(Grid::read_from("".as_bytes()), Err(GridError::Size));
        assert_eq!(Grid::read_from("##\n#\n".as_bytes()), Err(GridError::Size));
    }
    #[test]
    fn test_square_at() {
        for (raw_grid, x, y, width) in [
            ("##\n##\n", 0, 0, 2),
            ("#.#\n...\n#.#\n", 0, 0, 3),
            (".##\n.##\n...\n", 1, 0, 2),
        ] {
            let grid = Grid::read_from(raw_grid.as_bytes()).unwrap();
            assert_eq!(
                grid.square_at(x, y, width),
                Some(true),
                "square at grid {} position ({}, {}) width {}",
                raw_grid,
                x,
                y,
                width
            );
        }
    }
    #[test]
    fn test_count_squares() {
        for (raw_grid, squares) in [("##\n##\n", 1), ("#.#\n...\n#.#", 1), ("###\n###\n###", 5)] {
            let grid = Grid::read_from(raw_grid.as_bytes()).unwrap();
            assert_eq!(grid.count_squares(), squares);
        }
    }
    #[test]
    fn test_given_regular_squares() {
        let testdata = load_test_data!(GridTestData).expect("Failed to load test data");
        testdata.iter_grids(Grid::count_squares);
    }
    #[test]
    fn test_degenerate_squares() {
        let testdata = load_test_data!(GridTestData).expect("Failed to load test data");
        testdata.iter_grids(Grid::count_all_squares);
    }
}
