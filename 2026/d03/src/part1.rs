use crate::common::Solver;

/*
 * The inital instinct was to implement what is here now.
 * The second idea was to implement the Discrete Fourier Transform and accumulate
 * the points that fall directly on the x and y axis. The DFT would compute the
 * whole area in the frequency space, though and the 4 point lookup I implemented
 * in the Kernel struct is just faster than a dense n-by-n kernel.
 */

pub struct Part1;

impl Solver for Part1 {
    fn solve(input: &str) -> std::io::Result<u64> {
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

        let test_coord = |x: usize, y: usize| -> u64 {
            let found_square = signal[y][x] == '#'
                && signal[y + self.0][x] == '#'
                && signal[y][x + self.0] == '#'
                && signal[y + self.0][x + self.0] == '#';
            if found_square { 1 } else { 0 }
        };

        (0..(signal.len() - self.0))
            .map(|y| -> u64 {
                (0..(signal[y].len() - self.0))
                    .map(|x| test_coord(x, y))
                    .sum()
            })
            .sum()
    }
}

//////////////////////////////////////////////////////////////

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_5x5() {
        let map = "#...#\n.....\n.....\n.....\n#...#\n";
        assert_eq!(Part1::solve(map).unwrap(), 1);
    }

    #[test]
    fn test_4x4() {
        let map = ".#..#\n.....\n.....\n.#..#\n.....\n";
        assert_eq!(Part1::solve(map).unwrap(), 1);
    }

    #[test]
    fn test_2x2() {
        let map = ".....\n.....\n.##..\n.##..\n.....\n";
        assert_eq!(Part1::solve(map).unwrap(), 1);
    }

    #[test]
    fn test_noisy() {
        let map = "#.###\n.##.#\n##.##\n.#.#.\n.##.#\n";
        assert_eq!(Part1::solve(map).unwrap(), 1);
    }

    #[test]
    fn test_2_squares() {
        let map1 = "#..#\n.##.\n.##.\n#..#\n";
        let map2 = "#...#\n.....\n..#.#\n.....\n#.#.#\n";
        let map3 = "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#\n";
        let map4 = ".##..\n.##.#\n.....\n#.##.\n..##.\n";

        assert_eq!(Part1::solve(map1).unwrap(), 2);
        assert_eq!(Part1::solve(map2).unwrap(), 2);
        assert_eq!(Part1::solve(map3).unwrap(), 2);
        assert_eq!(Part1::solve(map4).unwrap(), 2);
    }

    #[test]
    fn test_5_squares() {
        let map = "#.#.#\n.....\n#.#.#\n.....\n#.#.#\n";

        assert_eq!(Part1::solve(map).unwrap(), 5);
    }

    #[test]
    fn test_saturated() {
        let map = "#####\n#####\n#####\n#####\n#####\n";

        assert_eq!(Part1::solve(map).unwrap(), 30);
    }
}
