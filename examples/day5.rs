use aoc2026::AdventOfCode;
use aoc2026::day5::Buttons;

fn main() {
    let cfg = AdventOfCode::get();
    let content = std::fs::read_to_string(cfg.input_filename).unwrap();
    let buttons = Buttons::parse(&content).unwrap();
    let sum: u64 = if cfg.part2 {
        buttons.find_with_max_digits(4).iter().sum::<u64>()
    } else {
        buttons.find(3).iter().sum::<u64>()
    };
    println!("sum is {} (part2={})", sum, cfg.part2);
}
