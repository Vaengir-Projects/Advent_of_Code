use std::collections::HashMap;

#[must_use]
#[allow(clippy::missing_panics_doc)]
pub fn process_part1(input: &str) -> usize {
    let mut map: HashMap<usize, usize> = HashMap::new();
    input
        .lines()
        .for_each(|line| *map.entry(line.trim().parse().unwrap()).or_insert(0) += 1);

    let mut sort: Vec<(usize, usize)> = map.into_iter().collect();
    sort.sort_by_key(|a| std::cmp::Reverse(a.1));

    sort.iter().take(3).map(|(id, _)| id).product()
}

#[must_use]
#[allow(clippy::missing_panics_doc)]
pub fn process_part2(input: &str) -> usize {
    let mut map: HashMap<usize, usize> = HashMap::new();
    input
        .lines()
        .for_each(|line| *map.entry(line.trim().parse().unwrap()).or_insert(0) += 1);

    let mut sort: Vec<(usize, usize)> = map.into_iter().collect();
    sort.sort_by_key(|a| a.1);

    sort.iter().take(3).map(|(id, _)| id).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const INPUT1: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn part1_works() {
        assert_eq!(process_part1(INPUT1), 186_276);
    }

    #[test]
    fn part2_works() {
        assert_eq!(process_part2(INPUT1), 193_050);
    }
}
