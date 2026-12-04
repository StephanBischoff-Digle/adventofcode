pub trait Solver {
    fn solve(input: &str) -> std::io::Result<u64>;
}
