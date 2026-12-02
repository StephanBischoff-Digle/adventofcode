use std::fs;
use std::io::Result;

mod common;
mod part1;
mod part2;

use common::Solver;
use part1::Part1;
use part2::Part2;

fn main() -> Result<()> {
    tracing_subscriber::fmt().compact().init();

    let input = fs::read_to_string("input.txt")?;

    println!("Part1: {}", Part1::solve(&input).expect("Failed Part 1"));
    println!("Part2: {}", Part2::solve(&input).expect("Failed Part 2"));

    Ok(())
}
