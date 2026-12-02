use crate::common::{Solver, waypoint_transitions};

use std::collections::{HashMap, HashSet};
use tracing::{debug, instrument};

pub struct Part2;

impl Solver for Part2 {
    #[instrument(skip(input))]
    fn solve(input: &str) -> std::io::Result<u64> {
        let mut acc = HashMap::new();
        for c in input.trim().chars() {
            acc.entry(c).and_modify(|v| *v += 1).or_insert(1);
        }

        debug!("waypoints: {:?}", acc);

        let waypoints = WaypointIterator::new(input.trim());
        let mut sum = 0;

        for point in waypoints {
            sum += point.transition_distance;
            sum += acc.get(&point.next_waypoint).map(|n| (n - 1) * 6).unwrap();
        }

        Ok(sum)
    }
}

#[derive(Debug)]
struct WaypointIterator {
    current: char,
    remaining: HashSet<char>,
}

struct NextWaypoint {
    transition_distance: u64,
    next_waypoint: char,
}

impl WaypointIterator {
    #[instrument]
    fn new(waypoints: &str) -> Self {
        Self {
            current: 'r',
            remaining: HashSet::from_iter(waypoints.chars()),
        }
    }
}

impl std::iter::Iterator for WaypointIterator {
    type Item = NextWaypoint;

    #[instrument]
    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining.is_empty() {
            debug!("No more waypoints!");
            return None;
        }

        debug!("Finding the next waypoint.");
        let next = self
            .remaining
            .iter()
            .max_by_key(|&c| waypoint_transitions(self.current, *c))?;

        debug!("Next waypoint: {next}");
        let next = NextWaypoint {
            transition_distance: waypoint_transitions(self.current, *next),
            next_waypoint: *next,
        };

        self.current = next.next_waypoint;
        self.remaining.remove(&next.next_waypoint);

        Some(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(Part2::solve("rybryb").unwrap(), 32);
        assert_eq!(Part2::solve("vrvbvg").unwrap(), 33);
        assert_eq!(Part2::solve("groovyyoyo").unwrap(), 55);
        assert_eq!(Part2::solve("roygbvroygbvroygbv").unwrap(), 103);
    }
}
