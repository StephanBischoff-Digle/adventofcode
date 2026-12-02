use crate::common::Solver;

pub struct Part1 {}

impl Solver for Part1 {
    fn solve(input: &str) -> std::io::Result<u64> {
        let input: Vec<char> = input.trim().chars().collect();

        let initial_move = distance('r', input[0]);
        let distance: u64 = input
            .windows(2)
            .map(|window| distance(window[0], window[1]))
            .sum();

        Ok(initial_move + distance)
    }
}

fn distance(a: char, b: char) -> u64 {
    let stick: &'static str = "roygbvroygbv";

    let idx_a = stick.find(a).expect("Failed to find waypoint");
    let idx_b = 1 + stick[(idx_a + 1)..]
        .find(b)
        .expect("Failed to find waypoint");

    idx_b as u64
}
