use std::collections::HashMap;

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

#[must_use]
#[allow(clippy::missing_panics_doc)]
pub fn process_part2(input: &str) -> usize {
    let rank: HashMap<char, usize> = "rvbgyo".chars().enumerate().map(|(i, c)| (c, i)).collect();

    let mut input: Vec<char> = input.trim().chars().collect();
    input.sort_by_key(|c| rank.get(c).copied().unwrap());

    let mut waypoints = "roygbv".chars().cycle().skip(1);

    input
        .iter()
        .map(|c| waypoints.by_ref().position(|w| w == *c).unwrap() + 1)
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

    #[test]
    fn part2_works() {
        assert_eq!(process_part2("rybryb"), 32);
    }

    #[test]
    fn part2_works1() {
        assert_eq!(process_part2("vrvbvg"), 33);
    }

    #[test]
    fn part2_works2() {
        assert_eq!(process_part2("groovyyoyo"), 55);
    }

    #[test]
    fn part2_works3() {
        assert_eq!(process_part2("roygbvroygbvroygbv"), 103);
    }
}
