use crate::common::{Op, Solver};

use itertools::Itertools;
use std::collections::HashSet;

pub struct Part1;

impl Solver for Part1 {
    fn solve(input: &str) -> std::io::Result<u64> {
        let buttons: Vec<Op> = input
            .split_whitespace()
            .map(|s| Op::from_str(s).unwrap())
            .collect();

        let mut numbers = HashSet::new();

        // Permutation with replacement
        for perm in itertools::repeat_n(buttons.iter(), 3).multi_cartesian_product() {
            let mut data = Data { value: 0 };
            data.apply_op(perm[0]);
            data.apply_op(perm[1]);
            data.apply_op(perm[2]);

            numbers.insert(data.value);
        }

        Ok(numbers.iter().sum())
    }
}

struct Data {
    value: u64,
}

impl Data {
    fn apply_op(&mut self, op: &Op) {
        match op {
            Op::Number { x } => self.value = self.value * 10 + *x,
            Op::Mul { x } => self.value *= x,
            Op::Div { x } => self.value /= x,
            Op::Replace { from, to } => {
                self.value = self
                    .value
                    .to_string()
                    .replace(*from, &to.to_string())
                    .parse()
                    .expect("Expected a valid result");
            }
            Op::Oct => {
                self.value = format!("{:o}", self.value)
                    .parse()
                    .expect("Expected the conversion to work");
            }
            Op::Bksp => self.value /= 10,
        }
    }
}
