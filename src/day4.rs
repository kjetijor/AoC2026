use std::{collections::HashSet, sync::LazyLock};

const COLORS: &str = "roygbv";
static ALLOWED_COLORS: LazyLock<HashSet<char>> = LazyLock::new(|| COLORS.chars().collect());

pub fn allowed_color(ch: char, allow_wildcard: bool) -> bool {
    match (ch, allow_wildcard) {
        ('?', true) => true,
        (ch, _) => ALLOWED_COLORS.contains(&ch),
    }
}

fn find_disallowed_char(s: &str, allow_wildcard: bool) -> Option<char> {
    s.chars().find(|ch| !allowed_color(*ch, allow_wildcard))
}

#[derive(PartialEq, Debug, Clone)]
pub struct BarCode(String);

impl BarCode {
    fn len(&self) -> usize {
        self.0.len()
    }
}

impl TryFrom<String> for BarCode {
    type Error = char;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.as_str().try_into()
    }
}

impl TryFrom<&str> for BarCode {
    type Error = char;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if let Some(invalid) = find_disallowed_char(value, true) {
            return Err(invalid);
        }
        Ok(BarCode(value.to_string()))
    }
}

fn partition_by<I>(a: I, width: usize) -> Vec<Vec<char>>
where
    I: IntoIterator<Item = char>,
{
    a.into_iter()
        .enumerate()
        .fold(vec![Vec::new(); width], |mut acc, (i, c)| {
            acc[i % width].push(c);
            acc
        })
}

#[derive(PartialEq, Debug, Eq, Clone)]
pub struct Program(String);

impl Program {
    pub fn run(&self) -> impl Iterator<Item = char> {
        self.0.chars().cycle()
    }
    pub fn len(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn produces(&self, barcode: &BarCode) -> bool {
        self.run()
            .zip(barcode.0.chars())
            .all(|(instruction, codepoint)| match (instruction, codepoint) {
                (_, '?') => true,
                (a, b) => a == b,
            })
    }
    pub fn find(barcode: &BarCode) -> Self {
        // for window size in 1 -> barcode length
        //   all       '?' -> a
        //.  one char  '?' -> pick char
        //.  more than one char -> abandon

        'outer: for program_length in 1..barcode.len() {
            let mut program = String::new();
            for partition in partition_by(barcode.0.chars(), program_length) {
                let mut unique: HashSet<_> = partition.into_iter().collect();
                let wildcard = unique.remove(&'?');
                if unique.len() == 1 {
                    program.push(unique.into_iter().nth(0).unwrap());
                } else if unique.is_empty() && wildcard {
                    program.push('o');
                } else {
                    assert!(unique.len() > 1);
                    continue 'outer;
                }
            }
            return Program(program);
        }
        Program(
            barcode
                .0
                .chars()
                .map(|ch| if ch == '?' { 'v' } else { ch })
                .collect(),
        )
    }
}

impl TryFrom<String> for Program {
    type Error = char;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.as_str().try_into()
    }
}

impl TryFrom<&str> for Program {
    type Error = char;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if let Some(invalid) = find_disallowed_char(value, false) {
            return Err(invalid);
        }
        Ok(Program(value.to_string()))
    }
}

impl std::fmt::Display for Program {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Program(\"{}\")", self.0)
    }
}

#[cfg(test)]
mod test {
    use crate::day4::{ALLOWED_COLORS, COLORS, allowed_color};

    use super::{BarCode, Program, partition_by};

    #[test]
    fn test_allowed_color() {
        for c in COLORS.chars() {
            assert!(allowed_color(c, true), "in allowed set, wildcard true");
            assert!(allowed_color(c, false), "in allowed set, wildcard false");
        }
        for c in ('a'..='z').filter(|ch| !ALLOWED_COLORS.contains(ch)) {
            assert!(
                !allowed_color(c, true),
                "outside allowed set, wildcard true"
            );
            assert!(
                !allowed_color(c, false),
                "outside allowed set, wildcard false"
            );
        }
        assert!(allowed_color('?', true));
        assert!(!allowed_color('?', false));
    }

    #[test]
    fn test_partition() {
        assert_eq!(
            partition_by("abcd".chars(), 2),
            vec![vec!['a', 'c'], vec!['b', 'd']]
        );
        assert_eq!(
            partition_by("abcde".chars(), 2),
            vec![vec!['a', 'c', 'e'], vec!['b', 'd']]
        );
        assert_eq!(partition_by("abc".chars(), 1), vec![vec!['a', 'b', 'c']]);
        assert_eq!(
            partition_by("abc".chars(), 3),
            vec![vec!['a'], vec!['b'], vec!['c']]
        );
    }

    #[test]
    fn test_barcode_try_from() {
        assert_eq!(BarCode::try_from("roygbv?"), Ok(BarCode("roygbv?".into())));
        assert_eq!(BarCode::try_from("w"), Err('w'));
    }

    #[test]
    fn test_produces() {
        for (input_program, barcode) in [
            ("ovyvo", "o??v???y"),
            ("bvbg", "??bg?v??"),
            ("b", "??b?????"),
        ] {
            let program: Program = input_program.try_into().unwrap();
            let barcode: BarCode = barcode.try_into().unwrap();
            assert!(program.produces(&barcode))
        }
    }

    #[test]
    fn test_find() {
        for (raw_barcode, raw_program) in [
            ("??b?", "b"),
            ("????", "o"),
            ("oryb", "oryb"),
            ("v", "v"),
            ("oyoy", "oy"),
            ("oy?oy", "oyo"),
        ] {
            let barcode = raw_barcode.try_into().unwrap();
            let found = Program::find(&barcode);
            assert_eq!(found.0, raw_program)
        }
    }

    #[test]
    fn test_givens() {
        for (raw_barcode, min_program) in [("o??v???y", 5), ("??bg?v??", 4), ("??b?????", 1)] {
            let barcode = raw_barcode.try_into().unwrap();
            let program = Program::find(&barcode);
            assert_eq!(
                program.len(),
                min_program,
                "expected min length program of {} for {} (got program instead {}/{})",
                min_program,
                raw_barcode,
                program,
                program.len()
            );
        }
    }
}
