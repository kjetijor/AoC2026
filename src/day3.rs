use std::{
    cmp::max,
    io::{BufRead, BufReader},
};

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
    fn test_remaining_givens() {
        let inputs = [
            ("#...#\n.....\n.....\n.....\n#...#\n", 1),
            (".#..#\n.....\n.....\n.#..#\n.....\n", 1),
            (".....\n.....\n.##..\n.##..\n.....\n", 1),
            ("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n", 1),
            (
                "
                #..#
                .##.
                .##.
                #..#
            ",
                2,
            ),
            (
                "
                #...#
                .....
                ..#.#
                .....
                #.#.#
            ",
                2,
            ),
            (
                "
            #...#..
            .......
            ..#...#
            .......
            #...#..
            .......
            ..#...#
            ",
                2,
            ),
            (
                ".##..
            .##.#
            .....
            #.##.
            ..##.
            ",
                2,
            ),
            (
                "
            #.#.#
            .....
            #.#.#
            .....
            #.#.#
            ",
                5,
            ),
            (
                "#####
                #####
                #####
                #####
                #####
                ",
                30,
            ),
        ];
        for (raw_grid, count) in inputs {
            let grid = Grid::read_from(raw_grid.as_bytes()).unwrap();
            assert_eq!(grid.count_squares(), count, "failed on grid {}", raw_grid);
        }
    }
}
