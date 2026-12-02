use crate::common::{Solver, waypoint_transitions};

pub struct Part1 {}

impl Solver for Part1 {
    fn solve(input: &str) -> std::io::Result<u64> {
        let input: Vec<char> = input.trim().chars().collect();

        let initial_move = waypoint_transitions('r', input[0]);
        let distance: u64 = input
            .windows(2)
            .map(|window| waypoint_transitions(window[0], window[1]))
            .sum();

        Ok(initial_move + distance)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(Part1::solve("obbvb").unwrap(), 16);
        assert_eq!(Part1::solve("roygbv").unwrap(), 11);
        assert_eq!(Part1::solve("vbgyor").unwrap(), 30);
        assert_eq!(Part1::solve("vvvvvv").unwrap(), 35);
    }
}
