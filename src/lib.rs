pub mod day2;
pub mod day3;

use std::env::args;

pub struct AdventOfCode {
    pub input_filename: String,
    pub part2: bool,
}

impl AdventOfCode {
    fn usage_exit(arg0: &String) -> ! {
        eprintln!("Usage: {} [--part2] <input file>", arg0);
        std::process::exit(1);
    }
    pub fn get() -> AdventOfCode {
        let mut part2_arg = None;
        let mut filename_arg = None;
        let input_args = args().collect::<Vec<String>>();
        let program_name = input_args.get(0).unwrap();
        if input_args.len() == 3 {
            part2_arg = input_args.get(1);
            filename_arg = input_args.get(2);
        } else if input_args.len() == 2 {
            filename_arg = input_args.get(1);
        } else {
            Self::usage_exit(program_name);
        }
        let part2 = match part2_arg {
            None => false,
            Some(s) => {
                if s == "--part2" {
                    true
                } else {
                    Self::usage_exit(program_name);
                }
            }
        };
        let input_filename = match filename_arg {
            Some(f) => f.clone(),
            None => Self::usage_exit(program_name),
        };
        AdventOfCode {
            input_filename,
            part2,
        }
    }
}

pub fn items_from_reader<T>(
    reader: impl std::io::BufRead,
    transform: fn(&str) -> T,
) -> impl Iterator<Item = T> {
    reader.lines().map(move |line| transform(&line.unwrap()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_from_reader_transforms_each_line() {
        let reader = std::io::Cursor::new("1\n2\n3\n");
        let items: Vec<i32> = items_from_reader(reader, |line| line.parse().unwrap()).collect();
        assert_eq!(items, vec![1, 2, 3]);
    }
}
