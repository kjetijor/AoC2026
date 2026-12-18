use aoc2026::AdventOfCode;
use aoc2026::day4::{Program, allowed_color};
use std::fs::{File, read_to_string};
use std::io::{self, BufRead, BufReader};

fn raw_barcodes(path: String) -> io::Result<Vec<String>> {
    let mut ret = Vec::new();
    for line in BufReader::new(File::open(path)?).lines() {
        let line = line?;
        let line = line.trim();
        if !line.is_empty() {
            ret.push(line.to_string())
        }
    }
    Ok(ret)
}

fn main() {
    let cfg = AdventOfCode::get();
    if cfg.part2 {
        let barcode = read_to_string(cfg.input_filename)
            .unwrap()
            .chars()
            .filter(|ch| allowed_color(*ch, true))
            .collect::<String>()
            .try_into()
            .unwrap();
        let program = Program::find(&barcode);
        println!("program has {} instructions", program.len());
    } else {
        let mut count = 0;
        for raw_barcode in raw_barcodes(cfg.input_filename).expect("failed to read barcodes") {
            let program = Program::find(&raw_barcode.try_into().unwrap());
            count += program.len()
        }
        println!("input has {} instructions", count);
    }
}
