pub mod day2;
pub mod day3;
pub mod day4;
pub mod day5;
pub mod brute;

use std::env::args;

/*
macro_rules! char_enum {
    (
        $(#[$meta:meta])*
        $vis:vis enum $Name:ident {
            $($Variant:ident => $ch:literal),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        $vis enum $Name {
            $($Variant),+
        }

        impl $Name {
            pub const fn as_char(self) -> char {
                match self {
                    $(Self::$Variant => $ch),+
                }
            }
        }

        impl From<$Name> for char {
            fn from(value: $Name) -> char {
                value.as_char()
            }
        }

        impl TryFrom<char> for $Name {
            type Error = char;

            fn try_from(value: char) -> Result<Self, Self::Error> {
                match value {
                    $($ch => Ok(Self::$Variant),)+
                    other => Err(other),
                }
            }
        }
    };
}

pub(crate) use char_enum; */

#[cfg(test)]
macro_rules! load_test_data {
    ($t:ty) => {{
        fn f() {}
        fn type_name_of<T>(_: T) -> &'static str {
            std::any::type_name::<T>()
        }

        let full_path = type_name_of(f);
        let fn_path = full_path.strip_suffix("::f").unwrap_or(full_path);

        // No semicolon here means the macro evaluates to this call's return value
        crate::internal_load_test_data::<$t>(fn_path)
    }};
}
#[cfg(test)]
pub(crate) use load_test_data;

#[cfg(test)]
pub fn internal_load_test_data<T: serde::de::DeserializeOwned>(
    caller: &str,
) -> Result<T, Box<dyn std::error::Error>> {
    let parts = caller
        .split("::")
        .map(str::to_string)
        .collect::<Vec<String>>();
    assert_eq!(parts[0], "aoc2026");
    assert_eq!(parts[2], "test");
    let path = format!("testdata/{}/{}.yaml", parts[1], parts[3]);
    let file = std::fs::File::open(path)?;
    Ok(serde_yaml::from_reader(file)?)
}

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
        let filename_arg;
        let input_args = args().collect::<Vec<String>>();
        let program_name = input_args.first().unwrap();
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
