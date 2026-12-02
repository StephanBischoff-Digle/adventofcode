pub trait Solver {
    fn solve(input: &str) -> std::io::Result<u64>;
}

pub fn waypoint_transitions(a: char, b: char) -> u64 {
    let stick: &'static str = "roygbvroygbv";

    let idx_a = stick.find(a).expect("Failed to find waypoint");
    let idx_b = 1 + stick[(idx_a + 1)..]
        .find(b)
        .expect("Failed to find waypoint {b}");

    idx_b as u64
}
