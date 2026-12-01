use crate::common::Solver;

use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::io::Result;

pub struct Part2 {}

impl Solver for Part2 {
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
        let mut prio_q = BinaryHeap::with_capacity(4);
        for (k, v) in histogram.iter() {
            prio_q.push((v, k));

            if prio_q.len() > 3 {
                prio_q.pop();
            }
        }

        // Compute the result
        let result = prio_q
            .iter()
            .map(|(_, k)| k.parse::<u64>().expect("Failed to parse line"))
            .product();

        Ok(result)
    }
}

#[cfg(test)]
mod test {
    use crate::common::Solver;

    use super::Part2;

    const INPUT: &'static str =
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76\n";

    #[test]
    fn testcase() {
        let expectation = 193050;
        let result = Part2::solve(INPUT);

        assert!(result.is_ok());
        assert_eq!(expectation, result.unwrap());
    }
}
