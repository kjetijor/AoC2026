use aoc2026::AdventOfCode;
use aoc2026::day3::Grid;

fn main() {
    let cfg = AdventOfCode::get();
    let raw_grid = std::fs::read_to_string(cfg.input_filename).expect("Failed to read input file");
    let grid = Grid::read_from(raw_grid.as_bytes()).unwrap();
    let count = if !cfg.part2 {
        grid.count_squares()
    } else {
        grid.count_all_squares()
    };
    println!("input has {} tree squares", count);
}
