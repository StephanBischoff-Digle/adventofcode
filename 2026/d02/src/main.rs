use std::fs;
use std::io::Result;

mod common;
mod part1;

use common::Solver;
use part1::Part1;

fn main() -> Result<()> {
    let input = fs::read_to_string("input.txt")?;

    println!("Part1: {}", Part1::solve(&input).expect("Failed Part 1"));

    Ok(())
}
