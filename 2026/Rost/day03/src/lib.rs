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

#[must_use]
#[allow(clippy::missing_panics_doc)]
pub fn process_part2(input: &str) -> usize {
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
                for (k, possible_row) in grid[i + 1..grid.len()].iter().enumerate() {
                    for (l, possible_char) in possible_row[0..j].iter().enumerate() {
                        if *possible_char == '#' {
                            let i: i64 = i.try_into().unwrap();
                            let j: i64 = j.try_into().unwrap();
                            let l: i64 = l.try_into().unwrap();
                            let k: i64 = k.try_into().unwrap();
                            let (v1, v2): (i64, i64) = (l - j, k + 1);
                            let Ok(x1): Result<usize, _> = (v2 + j).try_into() else {
                                continue;
                            };
                            let Ok(y1): Result<usize, _> = (i - v1).try_into() else {
                                continue;
                            };
                            let Ok(x2): Result<usize, _> = (v2 + v1 + j).try_into() else {
                                continue;
                            };
                            let Ok(y2): Result<usize, _> = (i - v1 + v2).try_into() else {
                                continue;
                            };
                            if x1 < grid.len()
                                && y1 < grid.len()
                                && x2 < grid.len()
                                && y2 < grid.len()
                                && grid[y1][x1] == '#'
                                && grid[y2][x2] == '#'
                            {
                                result += 1;
                            }
                        }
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

    #[test]
    fn part2_works2() {
        assert_eq!(
            process_part2(
                "\
.#...
....#
.....
#....
...#."
            ),
            1
        );
    }

    #[test]
    fn part2_works3() {
        assert_eq!(
            process_part2(
                "\
..#..
.....
#...#
.....
..#.."
            ),
            1
        );
    }

    #[test]
    fn part2_works4() {
        assert_eq!(
            process_part2(
                "\
....#..
.......
#......
.......
......#
.......
..#...."
            ),
            1
        );
    }

    #[test]
    fn part2_works5() {
        assert_eq!(
            process_part2(
                "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
            ),
            6
        );
    }

    #[test]
    fn part2_works6() {
        assert_eq!(
            process_part2(
                "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            ),
            6
        );
    }

    #[test]
    fn part2_works7() {
        assert_eq!(
            process_part2(
                "\
#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            5
        );
    }

    #[test]
    fn part2_works8() {
        assert_eq!(
            process_part2(
                "\
#######
#######
#######
#######
#######
#######
#######"
            ),
            196
        );
    }
}
