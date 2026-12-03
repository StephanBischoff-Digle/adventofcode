use crate::common::Solver;

/*
 * Here the DFT idea, still on my mind from Part1 would be more valuable.
 * Sadly, it is still more expensive than the naive version.
 * This Kernel adds another loop that determines the corner offset along the axis.
 * The maximum offset is the kernels size - 1.
 */

pub struct Part2;

impl Solver for Part2 {
    fn solve(input: &str) -> std::io::Result<u64> {
        // This is all the same as Part1. The computation happens in the Kernel.

        let map: Vec<Vec<char>> = input
            .trim()
            .split_whitespace()
            .map(|line| line.chars().collect::<Vec<char>>())
            .collect();

        let max_kernel = map.len().min(map[0].len());
        let count = (1..max_kernel)
            .map(|size| Kernel(size).correlate(&map))
            .sum();

        Ok(count)
    }
}
struct Kernel(usize);

impl Kernel {
    fn correlate(&self, signal: &[Vec<char>]) -> u64 {
        if self.0 > signal.len() {
            return 0;
        }

        let test_coord = |x: usize, y: usize, alpha: usize| -> u64 {
            let found_square = signal[y][x + alpha] == '#'
                && signal[y + self.0 - alpha][x] == '#'
                && signal[y + alpha][x + self.0] == '#'
                && signal[y + self.0][x + self.0 - alpha] == '#';
            if found_square { 1 } else { 0 }
        };

        (0..(signal.len() - self.0))
            .map(|y| -> u64 {
                (0..(signal[y].len() - self.0))
                    .map(|x| -> u64 {
                        (0..(self.0))
                            .map(|alpha| -> u64 { test_coord(x, y, alpha) })
                            .sum()
                    })
                    .sum()
            })
            .sum()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_single_rotational() {
        let map1 = "#...#\n.....\n.....\n.....\n#...#\n";
        let map2 = ".#...\n....#\n.....\n#....\n...#.\n";
        let map3 = "..#..\n.....\n#...#\n.....\n..#..\n";
        let map4 = "....#..\n.......\n#......\n.......\n......#\n.......\n..#....\n";

        assert_eq!(Part2::solve(map1).unwrap(), 1);
        assert_eq!(Part2::solve(map2).unwrap(), 1);
        assert_eq!(Part2::solve(map3).unwrap(), 1);
        assert_eq!(Part2::solve(map4).unwrap(), 1);
    }

    #[test]
    fn test_six_squares() {
        let map1 = "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#\n";
        let map2 = "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..\n";

        assert_eq!(Part2::solve(map1).unwrap(), 6);
        assert_eq!(Part2::solve(map2).unwrap(), 6);
    }

    #[test]
    fn test_noisy() {
        let map = "#.###\n.##.#\n##.##\n.#.#.\n.##.#\n";

        assert_eq!(Part2::solve(map).unwrap(), 5);
    }

    #[test]
    fn test_saturated() {
        let map = "#######\n#######\n#######\n#######\n#######\n#######\n#######\n";

        assert_eq!(Part2::solve(map).unwrap(), 196);
    }
}
