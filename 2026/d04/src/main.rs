use std::fs;
use std::io;

mod common;
mod part1;
mod part2;
use common::Solver;
use part1::Part1;
use part2::Part2;

use tracing::Level;

fn main() -> io::Result<()> {
    tracing_subscriber::fmt()
        .compact()
        .with_max_level(Level::INFO)
        .init();

    let input = fs::read_to_string("input.txt")?;

    println!("Part 1: {}", Part1::solve(&input)?);
    println!("Part 2: {}", Part2::solve(&input)?);

    Ok(())
}
