use aoc2026::AdventOfCode;
use aoc2026::day2::Program;

fn main() {
    let cfg = AdventOfCode::get();
    let input_program =
        std::fs::read_to_string(cfg.input_filename).expect("Failed to read input file");
    let mut program: Program = input_program.trim().try_into().unwrap();
    if cfg.part2 {
        program = program.optimize();
    }
    println!("Steps (part2={}): {}", cfg.part2, program.run());
}
