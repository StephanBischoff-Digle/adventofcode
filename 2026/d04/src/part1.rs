use tracing::{Level, debug, info, instrument, span};

use crate::common::Solver;

pub struct Part1;

impl Solver for Part1 {
    #[instrument(skip(input))]
    fn solve(input: &str) -> std::io::Result<u64> {
        Ok(input.split_whitespace().map(solve_line).sum())
    }
}

#[instrument(skip(line))]
fn solve_line(line: &str) -> u64 {
    let line_vec: Vec<char> = line.chars().collect();

    // BUG: This whole construction disgusts me
    for chunk_size in 1..line.len() {
        let size_span = span!(Level::DEBUG, "chunk_loop", chunk_size);
        let _guard = size_span.enter();

        let chunks: Vec<&[char]> = line_vec.chunks(chunk_size).collect();
        debug!("{:?}", chunks);
        let n_chunks = chunks[0].len();

        let mut found = true;
        for idx in 0..n_chunks {
            let mut current = '?';
            for chunk in chunks.iter() {
                if idx >= chunk.len() {
                    break;
                }

                if chunk[idx] != '?' && current == '?' {
                    current = chunk[idx];
                    continue;
                }

                if chunk[idx] != '?' && chunk[idx] != current {
                    found = false;
                    break;
                }
            }
            if !found {
                break;
            }
        }

        if found {
            info!("found solution for \"{line}\" -> {chunk_size}");
            return chunk_size as u64;
        }
    }

    info!("found solution for \"{line}\" -> {}", line.len());
    line.len() as u64
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn first() {
        let input = "rgbrgbrgbr";
        assert_eq!(solve_line(input), 3);
    }

    #[test]
    fn second() {
        let input = "?rv";
        assert_eq!(solve_line(input), 2);
    }

    #[test]
    fn third() {
        let input = "o??v???y";
        assert_eq!(solve_line(input), 5);
    }

    #[test]
    fn fourth() {
        let input = "??bg?v??";
        assert_eq!(solve_line(input), 4);
    }

    #[test]
    fn fifth() {
        let input = "??b?????";
        assert_eq!(solve_line(input), 1);
    }

    #[test]
    fn sixth() {
        let input = "???";
        assert_eq!(solve_line(input), 1);
    }

    #[test]
    fn full() {
        let input = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???\n";
        assert_eq!(Part1::solve(input).unwrap(), 16);
    }

    #[test]
    fn input_test_1() {
        let input = "?b???y??";
        assert_eq!(solve_line(input), 3);
    }

    #[test]
    fn input_test_2() {
        let input = "oy??y";
        assert_eq!(solve_line(input), 3);
    }
}
