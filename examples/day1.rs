use std::collections::HashMap;
use std::env::{args, vars};
use std::io::BufRead;

fn day1<T: std::io::Read>(rdr: T, top: bool) -> u64 {
    let mut items: HashMap<u64, usize> = HashMap::new();
    for line in std::io::BufReader::new(rdr).lines() {
        let item = line.unwrap().parse::<u64>().unwrap();
        *items.entry(item).or_insert(0) += 1;
    }
    topk(&items, 3, top)
        .iter()
        .fold(1, |accum, &(item, _)| accum * item)
}

fn topk(items: &HashMap<u64, usize>, k: usize, top: bool) -> Vec<(u64, usize)> {
    let mut result: Vec<(u64, usize)> = items
        .iter()
        .map(|(&value, &count)| (value, count))
        .collect();
    if top {
        result.sort_by(|(_, a), (_, b)| b.cmp(a));
    } else {
        result.sort_by(|(_, a), (_, b)| a.cmp(b));
    }
    result.truncate(k);
    result
}

fn main() {
    let args: Vec<String> = args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <input_file>", args[0]);
        std::process::exit(1);
    }
    let top = !vars().any(|i| i.0 == "BOTTOM");
    let input_file = &args[1];
    let file = std::fs::File::open(input_file).expect("Failed to open input file");
    let result = day1(file, top);
    println!("{result}");
}

#[cfg(test)]
mod test {
    use super::day1;

    #[test]
    fn test_day1_given() {
        let given = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!(186276, day1(given.as_bytes(), true));
    }
}
