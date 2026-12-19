use std::collections::{HashMap, HashSet};
use super::brute::MultiProduct;

#[derive(PartialEq, Eq, Debug, Default)]
pub struct Microwave(u64);

fn octalize(v: u64) -> u64 {
    format!("{:o}", v).parse().unwrap()
}

fn transpose(v: u64, i: u64, j: u64) -> u64 {
    assert!(i < 10 && j < 10);
    let s = format!("{}", v);
    let ci = char::from_digit(i as u32, 10).unwrap();
    let cj = char::from_digit(j as u32, 10).unwrap();
    s.replace(ci, &cj.to_string()).parse().unwrap()
}

impl Microwave {
    fn apply_one(self, button: Button) -> Microwave {
        let next = match button {
            Button::Value(v) => self.0 * 10u64.pow(v.ilog10()+1) + v,
            Button::Multiply(v) => self.0 * v,
            Button::Divide(v) => self.0 / v,
            Button::Backspace => self.0 / 10,
            Button::Octalize => octalize(self.0),
            Button::Transpose(i, j) => transpose(self.0, i, j),
        };
        Microwave(next)
    }
    pub fn apply(self, sequence: &Buttons) -> Microwave {
        let mut ret = self;
        for button in &sequence.0 {
            ret = ret.apply_one(*button);
        }
        ret
    }
    pub fn display(&self) -> String {
        format!("{}", self.0)
    }
}

#[derive(Debug,PartialEq,Eq)]
pub struct Buttons(Vec<Button>);

impl std::fmt::Display for Buttons {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some((last, items)) = self.0.split_last() {
            for item in items {
                write!(f, "{} ", item)?;
            }
            write!(f, "{}", last)
        } else {
            Ok(())
        }
    }
}

impl Buttons {
    pub fn parse(input: &str) -> Result<Self, &'static str> {
        let mut ret = Vec::new();
        let mut input = input.trim();
        while !input.is_empty() {
            let (button, rest) = Button::parse_one(input)?;
            ret.push(button);
            input = rest;
        }
        Ok(Buttons(ret))
    }
    fn find_with_buttons(&self, max_presses: usize) -> (HashSet<u64>, HashMap<u64, Buttons>) {
        let mut digits = HashSet::new();
        digits.insert(0);
        let mut digit_buttons = HashMap::new();
        digit_buttons.insert(0, Buttons(vec![]));
        let pool: Vec<_> = std::iter::repeat_n(self.0.clone(), max_presses).collect();
        for permutation in MultiProduct::new(&pool[..]) {
            let microwave = Microwave::default();
            let permutation = permutation.into_iter().copied().collect::<Vec<_>>();
            let button_sequence = Buttons(permutation);
            let microwave = microwave.apply(&button_sequence);
            if digits.insert(microwave.0) {
                digit_buttons.insert(microwave.0, button_sequence);
            }
        }
        (digits, digit_buttons)
    }
    pub fn find(&self, max_presses: usize) -> HashSet<u64> {
        self.find_with_buttons(max_presses).0
    }
    pub fn find_with_max_digits(&self, max_digits: u32) -> HashSet<u64> {
        fn recursive_search(max_digits: u32, available: &Buttons, state: &[Button], visited: &mut HashSet<u64>) {
            //eprintln!("state {:?}", state);
            let max_number = 10u64.pow(max_digits);
            for button in &available.0 {
                let mut current = state.to_vec();
                current.push(*button);
                let buttons = Buttons(current);
                let state = Microwave::default().apply(&buttons);
                if visited.contains(&state.0) {
                    continue
                }
                if state.0 < max_number {
                    visited.insert(state.0);
                    recursive_search(max_digits, available, &buttons.0[..], visited);
                }
            }
        }
        let mut ret = HashSet::new();
        recursive_search(max_digits, self, &Vec::new(), &mut ret);
        ret
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Button {
    Value(u64),
    Multiply(u64),
    Divide(u64),
    Transpose(u64, u64),
    Octalize,
    Backspace,
}

impl std::fmt::Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self {
            Button::Value(d) => write!(f, "[{}]", d),
            Button::Multiply(d) => write!(f, "[*{}]", d),
            Button::Divide(d) => write!(f, "[/{}]", d),
            Button::Transpose(a, b) => write!(f, "[{}->{}]", a, b),
            Button::Octalize => write!(f, "[oct]"),
            Button::Backspace => write!(f, "[bksp]")
        }
    }
}

impl Button {
    fn parse_one(input: &str) -> Result<(Self, &str), &'static str> {
        let input = input.trim_start_matches(" ");
        if input.len() < 3 {
            return Err("too short");
        }
        if input.chars().nth(0) != Some('[') {
            return Err("missing opening [");
        }
        let closing = input.find(']').ok_or("no closing ]")?;
        let remainder = &input[closing + 1..];
        Ok((Self::inner_parse(&input[1..closing])?, remainder))
    }
    fn inner_parse(input: &str) -> Result<Self, &'static str> {
        if input == "oct" {
            Ok(Button::Octalize)
        } else if input == "bksp" {
            Ok(Button::Backspace)
        } else if let Ok(number) = input.parse() {
            Ok(Button::Value(number))
        } else if let Some(number) = input.strip_prefix("*") {
            Ok(Button::Multiply(
                number.parse().map_err(|_| "multiply: bad number")?,
            ))
        } else if let Some(number) = input.strip_prefix("/") {
            Ok(Button::Divide(
                number.parse().map_err(|_| "divide: bad number")?,
            ))
        } else if let Some((i, j)) = input.split_once("->") {
            match (i.parse(), j.parse()) {
                (Err(_), _) => Err("transpose: bad from number"),
                (_, Err(_)) => Err("transpose: bad to number"),
                (Ok(a), Ok(b)) => Ok(Button::Transpose(a, b)),
            }
        } else {
            Err("bad input")
        }
    }
}

impl std::fmt::Display for Microwave {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Microwave(\"{}\")", self.0)
    }
}

#[cfg(test)]
mod test {
use crate::day5::Microwave;

    use super::{Button,Buttons};
    const GIVEN: &str = " 1: [9][oct][bksp]
                            2: [9][/2][/2]
                            4: [9][/2]
                            5: [9][oct][/2]
                            8: [9][*9][bksp]
                            9: [9]
                            11: [9][oct]
                            13: [9][oct][oct]
                            36: [9][/2][*9]
                            40: [9][*9][/2]
                            49: [9][9][/2]
                            81: [9][*9]
                            89: [9][*9][1->9]
                            99: [9][9]
                            119: [9][oct][9]
                            121: [9][*9][oct]
                            143: [9][9][oct]
                            729: [9][*9][*9]
                            819: [9][*9][9]
                            891: [9][9][*9]
                            999: [9][9][9]";
    #[test]
    fn test_inner_pares() {
        for (input, expected) in [
            ("1", Button::Value(1)),
            ("2", Button::Value(2)),
            ("9", Button::Value(9)),
            ("19", Button::Value(19)),
            ("*1", Button::Multiply(1)),
            ("*0", Button::Multiply(0)),
            ("/9", Button::Divide(9)),
            ("/1", Button::Divide(1)),
            ("1->2", Button::Transpose(1, 2)),
            ("oct", Button::Octalize),
            ("bksp", Button::Backspace),
        ] {
            assert_eq!(Button::inner_parse(input), Ok(expected));
        }
    }
    #[test]
    fn test_parse_one() {
        assert_eq!(Button::parse_one("[1][2]"), Ok((Button::Value(1), "[2]")));
        assert_eq!(Button::parse_one("[1]"), Ok((Button::Value(1), "")));
        assert!(Button::parse_one("").is_err());
        assert!(Button::parse_one("10[20]").is_err())
    }
    #[test]
    fn test_parse() {
        assert_eq!(
            Buttons::parse("[1][2][/10]"),
            Ok(Buttons(vec![Button::Value(1), Button::Value(2), Button::Divide(10)]))
        );
        assert_eq!(
            Buttons::parse(" [1] [2] [/10] "),
            Ok(Buttons(vec![Button::Value(1), Button::Value(2), Button::Divide(10)]))
        );
    }
    #[test]
    fn test_apply() {
        for (init, expected, button) in [
            (0, 9, Button::Value(9)),
            (9, 99, Button::Value(9)),
            (0, 1, Button::Value(1)),
            (1, 3, Button::Multiply(3)),
            (99, 11, Button::Divide(9)),
            (0, 2, Button::Transpose(0, 2)),
            (101, 131, Button::Transpose(0, 3)),
            (0, 0, Button::Backspace),
            (101, 10, Button::Backspace),
        ] {
            let start = Microwave(init);
            let end = start.apply_one(button);
            assert_eq!(
                Microwave(expected),
                end,
                "failed for {} apply({:?}) -> {} (got: {})",
                init,
                button,
                expected,
                end
            );
        }
    }
    #[test]
    fn test_nine_nine_div2() {
        for (expected, raw_buttons) in [
            (9, "[9]"),
            (99, "[9][9]"),
            (49, "[9][9][/2]")
        ] {
            let buttons = Buttons::parse(raw_buttons).unwrap();
            let result = Microwave(0).apply(&buttons);
            assert_eq!(Microwave(expected), result, "{} -> {} (expected: {})", raw_buttons, expected, result);
        }
    }
    #[test]
    fn given_numbers() {
        for (num, raw_buttons) in GIVEN.split("\n").map(|s|s.trim().split_once(": ").unwrap()) {
            let buttons = Buttons::parse(raw_buttons).unwrap();
            let microwave = Microwave(0);
            let result = microwave.apply(&buttons);
            assert_eq!(Microwave(num.parse().unwrap()), result, "{}: {} (got: {}, parsed {})", num, raw_buttons, result, buttons);
        }
    }
    #[test]
    fn test_part_two_given_sum() {
        let buttons = Buttons::parse("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap();
        let digits = buttons.find_with_max_digits(4);
        assert_eq!(digits.iter().sum::<u64>(), 35332647);
    }
    #[test]
    fn test_given_sum() {
        let buttons = Buttons::parse("[9] [*9] [/2] [1->9] [oct] [bksp]").unwrap();
        let digits = buttons.find(3);
        assert_eq!(digits.iter().sum::<u64>(), 4268);
    }
}
