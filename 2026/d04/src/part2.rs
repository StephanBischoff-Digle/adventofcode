use tracing::{Level, debug, info, instrument, span};

use crate::common::Solver;

pub struct Part2;

impl Solver for Part2 {
    fn solve(input: &str) -> std::io::Result<u64> {
        let cleaned: String = input.replace("\n", "").into();
        Ok(solve_line(&cleaned))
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
