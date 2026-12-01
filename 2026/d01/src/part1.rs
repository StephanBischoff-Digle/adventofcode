use crate::common::Solver;

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::io::Result;

pub struct Part1 {}

impl Solver for Part1 {
    fn solve(input: &str) -> Result<u64> {
        // Compile the histogram in O(n)
        let mut histogram = HashMap::new();
        for line in input.lines() {
            if line.is_empty() {
                continue;
            }

            histogram.entry(line).and_modify(|v| *v += 1).or_insert(1);
        }

        // Insert into the priority queue in O(n)
        let mut prio_q: BinaryHeap<Reverse<(i32, &str)>> = BinaryHeap::with_capacity(4);
        for (k, v) in histogram.into_iter() {
            prio_q.push(Reverse((v, k)));

            if prio_q.len() > 3 {
                prio_q.pop();
            }
        }

        // Compute the result
        let result = prio_q
            .iter()
            .map(|Reverse((_, k))| k.parse::<u64>().expect("Failed to parse line"))
            .product();

        Ok(result)
    }
}
