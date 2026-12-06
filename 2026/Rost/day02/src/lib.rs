#[must_use]
#[allow(clippy::missing_panics_doc)]
pub fn process_part1(input: &str) -> usize {
    let mut waypoints = "roygbv".chars().cycle().skip(1);

    input
        .trim()
        .chars()
        .map(|c| waypoints.by_ref().position(|w| w == c).unwrap() + 1)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_works() {
        assert_eq!(process_part1("obbvb"), 16);
    }

    #[test]
    fn part1_works1() {
        assert_eq!(process_part1("roygbv"), 11);
    }
    #[test]
    fn part1_works2() {
        assert_eq!(process_part1("vbgyor"), 30);
    }

    #[test]
    fn part1_works3() {
        assert_eq!(process_part1("vvvvvv"), 35);
    }
}
