use crate::common::{Op, Solver};

use std::collections::HashSet;

pub struct Part2;

impl Solver for Part2 {
    fn solve(input: &str) -> std::io::Result<u64> {
        let buttons: Vec<Op> = input
            .split_whitespace()
            .map(|s| Op::from_str(s).unwrap())
            .collect();

        let mut numbers = HashSet::new();
        numbers.insert(0);
        let mut last_len = numbers.len();
        loop {
            let mut new_numbers = HashSet::new();
            for number in numbers.iter().cloned() {
                for op in buttons.iter() {
                    new_numbers.insert(Data { value: number }.apply_op(&op).value);
                }
            }
            numbers.extend(new_numbers.iter());

            if last_len == numbers.len() {
                break;
            }
            last_len = numbers.len();
        }

        Ok(numbers.iter().sum())
    }
}

struct Data {
    value: u64,
}

impl Data {
    fn apply_op(self, op: &Op) -> Self {
        let mut application = self.value;
        match op {
            Op::Number { x } => application = application * 10 + *x,
            Op::Mul { x } => application *= x,
            Op::Div { x } => application /= x,
            Op::Replace { from, to } => {
                application = application
                    .to_string()
                    .replace(*from, &to.to_string())
                    .parse()
                    .expect("Expected a valid result");
            }
            Op::Oct => {
                application = format!("{:o}", application)
                    .parse()
                    .expect("Expected the conversion to work");
            }
            Op::Bksp => application /= 10,
        }

        if application < 10000 {
            Self { value: application }
        } else {
            Self { value: self.value }
        }
    }
}
