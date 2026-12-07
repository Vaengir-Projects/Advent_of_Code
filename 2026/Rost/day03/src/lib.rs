#[must_use]
#[allow(clippy::missing_panics_doc)]
pub fn process_part1(input: &str) -> usize {
    let mut result = 0;
    let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    for (i, row) in grid.iter().enumerate() {
        for (j, char) in row.iter().enumerate() {
            if *char == '#' {
                for (k, potential_tree) in row[j..row.len()].iter().enumerate() {
                    if k == 0 {
                        continue;
                    }
                    if *potential_tree == '#'
                        && i + k < grid.len()
                        && j + k < grid.len()
                        && grid[i + k][j] == '#'
                        && grid[i + k][j + k] == '#'
                    {
                        result += 1;
                    }
                }
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_works1() {
        assert_eq!(
            process_part1(
                "\
#...#
.....
.....
.....
#...#"
            ),
            1
        );
    }

    #[test]
    fn part1_works2() {
        assert_eq!(
            process_part1(
                "\
.#..#
.....
.....
.#..#
....."
            ),
            1
        );
    }

    #[test]
    fn part1_works3() {
        assert_eq!(
            process_part1(
                "\
.....
.....
.##..
.##..
....."
            ),
            1
        );
    }

    #[test]
    fn part1_works4() {
        assert_eq!(
            process_part1(
                "\
#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            1
        );
    }

    #[test]
    fn part1_works5() {
        assert_eq!(
            process_part1(
                "\
#..#
.##.
.##.
#..#"
            ),
            2
        );
    }

    #[test]
    fn part1_works6() {
        assert_eq!(
            process_part1(
                "\
#...#
.....
..#.#
.....
#.#.#"
            ),
            2
        );
    }

    #[test]
    fn part1_works7() {
        assert_eq!(
            process_part1(
                "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#"
            ),
            2
        );
    }

    #[test]
    fn part1_works8() {
        assert_eq!(
            process_part1(
                "\
.##..
.##.#
.....
#.##.
..##."
            ),
            2
        );
    }

    #[test]
    fn part1_works9() {
        assert_eq!(
            process_part1(
                "\
#.#.#
.....
#.#.#
.....
#.#.#"
            ),
            5
        );
    }

    #[test]
    fn part1_works10() {
        assert_eq!(
            process_part1(
                "\
#####
#####
#####
#####
#####"
            ),
            30
        );
    }

    #[test]
    fn part2_works1() {
        assert_eq!(
            process_part2(
                "\
#...#
.....
.....
.....
#...#"
            ),
            1
        );
    }
}
