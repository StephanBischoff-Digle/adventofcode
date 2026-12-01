use std::io::Result;

use crate::common::Solver;

mod common;
mod part1;
mod part2;

fn main() -> Result<()> {
    let input = std::fs::read_to_string("input.txt")?;

    println!("Part 1: {}", part1::Part1::solve(&input)?);
    println!("Part 2: {}", part2::Part2::solve(&input)?);

    Ok(())
}
