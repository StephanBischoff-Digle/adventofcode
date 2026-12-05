pub trait Solver {
    fn solve(input: &str) -> std::io::Result<u64>;
}

#[derive(Debug)]
pub enum Op {
    Number { x: u64 },
    Mul { x: u64 },
    Div { x: u64 },
    Replace { from: char, to: char },
    Oct,
    Bksp,
}

impl Op {
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "[bksp]" => Some(Self::Bksp),
            "[oct]" => Some(Self::Oct),
            _ => {
                let inner = s.strip_circumfix('[', ']')?;
                if inner.starts_with('*') {
                    Some(Self::Mul {
                        x: inner[1..].parse().ok()?,
                    })
                } else if inner.starts_with('/') {
                    Some(Self::Div {
                        x: inner[1..].parse().ok()?,
                    })
                } else {
                    // just a digit
                    if inner.len() == 1 {
                        Some(Self::Number {
                            x: inner.parse().ok()?,
                        })
                    } else {
                        // the replacement case
                        Some(Self::Replace {
                            from: inner.chars().nth(0)?,
                            to: inner.chars().nth(3)?,
                        })
                    }
                }
            }
        }
    }
}
