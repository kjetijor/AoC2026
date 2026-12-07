use std::sync::LazyLock;
use std::{
    collections::{HashMap, HashSet},
    ops::ControlFlow,
};

#[derive(Debug, PartialEq)]
pub enum Error {
    InvalidCodePoint(char),
    Empty,
}

impl std::error::Error for Error {}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::InvalidCodePoint(ch) => write!(f, "Invalid codepoint {}", ch),
            Error::Empty => write!(f, "Empty"),
        }
    }
}

const TAPE: &str = "roygbv";
static TAPE_INDEX: LazyLock<HashMap<char, usize>> =
    LazyLock::new(|| TAPE.char_indices().map(|(a, b)| (b, a)).collect());

fn distance(start: &char, end: &char) -> Option<usize> {
    if let (Some(start_i), Some(end_i)) = (TAPE_INDEX.get(start), TAPE_INDEX.get(end)) {
        if end_i > start_i {
            Some(end_i - start_i)
        } else {
            Some(end_i + TAPE.len() - start_i)
        }
    } else {
        None
    }
}

#[derive(Debug, PartialEq)]
pub struct Program(String);

impl TryFrom<String> for Program {
    type Error = Error;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.as_str().try_into()
    }
}

impl TryFrom<&str> for Program {
    type Error = Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value.is_empty() {
            return Err(Error::Empty);
        }
        let valid: HashSet<char> = TAPE.chars().collect();
        let firstbad = value.chars().try_for_each(|ch| {
            if valid.contains(&ch) {
                ControlFlow::Continue(())
            } else {
                ControlFlow::Break(ch)
            }
        });
        if let ControlFlow::Break(ch) = firstbad {
            Err(Error::InvalidCodePoint(ch))
        } else {
            Ok(Program(value.into()))
        }
    }
}

impl Program {
    pub fn run(&self) -> usize {
        let mut moved = 0;
        let mut pos = 0;
        let tape: Vec<char> = TAPE.chars().collect();
        for c in self.0.chars() {
            if &c == tape.get(pos % tape.len()).unwrap() {
                moved += 6;
            }
            while tape.get(pos % tape.len()).unwrap() != &c {
                moved += 1;
                pos += 1;
            }
        }
        moved
    }
    pub fn optimize(&self) -> Program {
        let mut program = self.0.chars().collect::<Vec<_>>();
        program.insert(0, 'r');
        for i in 0..program.len() - 1 {
            let ch_i = program.get(i).unwrap();
            let mut max_distance = 0;
            let mut max_distance_at = 0;
            for j in i + 1..program.len() {
                let distance = distance(ch_i, program.get(j).unwrap()).unwrap();
                if distance > max_distance {
                    max_distance = distance;
                    max_distance_at = j;
                }
                if distance == 6 {
                    break;
                }
            }
            program.swap(i + 1, max_distance_at);
        }
        assert_eq!(program.first(), Some(&'r'));
        program.remove(0);
        Program(program.iter().collect())
    }
}

#[cfg(test)]
mod test {
    use super::{Program, TAPE, distance};

    #[test]
    fn test_from() {
        assert_eq!(Program::try_from(TAPE), Ok(Program(TAPE.to_string())));
    }

    #[test]
    fn test_givens() {
        assert_eq!(Program::try_from("o").unwrap().run(), 1);
        assert_eq!(Program::try_from("ob").unwrap().run(), 4);
        assert_eq!(Program::try_from("obb").unwrap().run(), 10);
        assert_eq!(Program::try_from("roygbv").unwrap().run(), 11);
        assert_eq!(Program::try_from("vbgyor").unwrap().run(), 30);
        assert_eq!(Program::try_from("vvvvvv").unwrap().run(), 35);
    }

    #[test]
    fn test_distance() {
        for (start, end, expected) in [
            ('r', 'r', Some(6)),
            ('r', 'o', Some(1)),
            ('r', 'y', Some(2)),
            ('r', 'g', Some(3)),
            ('r', 'v', Some(5)),
            ('v', 'r', Some(1)),
            ('v', 'b', Some(5)),
            ('b', 'b', Some(6)),
            (' ', 'r', None),
            ('r', ' ', None),
            (' ', ' ', None),
        ] {
            assert_eq!(distance(&start, &end), expected)
        }
    }

    #[test]
    fn test_optimize() {
        assert_eq!(
            Program(String::from("rybryb")).optimize(),
            Program(String::from("rrbbyy"))
        );
    }

    #[test]
    fn test_distance_optimized() {
        for (input_program, optimized_distance) in [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ] {
            let program = Program(input_program.to_string());
            let optimized = program.optimize().0;
            assert_eq!(
                program.optimize().run(),
                optimized_distance,
                "for program {} got {}",
                input_program,
                optimized
            );
        }
    }
}
