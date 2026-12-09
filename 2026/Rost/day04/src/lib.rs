use std::collections::HashSet;

#[must_use]
#[allow(clippy::missing_panics_doc)]
pub fn process_part1(input: &str) -> usize {
    let mut result: usize = 0;
    for line in input.lines().map(str::trim) {
        let mut given_colors: HashSet<char> = line.chars().collect();
        given_colors.retain(|c| *c != '?');
        if given_colors.is_empty() || given_colors.len() == 1 {
            result += 1;
            continue;
        }
        for amount in given_colors.len()..=line.len() {
            if (0..amount).all(|offset| all_equal(line.chars().skip(offset).step_by(amount))) {
                result += amount;
                break;
            }
        }
    }

    result
}

fn all_equal<I>(iter: I) -> bool
where
    I: IntoIterator<Item = char>,
{
    let mut values_to_check = iter.into_iter().filter(|x| *x != '?');
    match values_to_check.next() {
        Some(first) => values_to_check.all(|x| x == first),
        None => true,
    }
}

#[must_use]
#[allow(clippy::missing_panics_doc)]
pub fn process_part2(input: &str) -> usize {
    let line: String = input.lines().map(str::trim).collect();
    let mut given_colors: HashSet<char> = line.chars().collect();
    given_colors.retain(|c| *c != '?');
    for amount in given_colors.len()..=line.len() {
        if (0..amount).all(|offset| all_equal(line.chars().skip(offset).step_by(amount))) {
            return amount;
        }
    }

    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_works1() {
        assert_eq!(process_part1("rgbrgbrgbr"), 3);
    }

    #[test]
    fn part1_works2() {
        assert_eq!(process_part1("?rv"), 2);
    }

    #[test]
    fn part1_works3() {
        assert_eq!(process_part1("o??v???y"), 5);
    }

    #[test]
    fn part1_works4() {
        assert_eq!(process_part1("??bg?v??"), 4);
    }

    #[test]
    fn part1_works5() {
        assert_eq!(process_part1("??b?????"), 1);
    }

    #[test]
    fn part1_works6() {
        assert_eq!(process_part1("???"), 1);
    }

    #[test]
    fn part1_works7() {
        assert_eq!(process_part1("rgb"), 3);
    }

    #[test]
    fn part1_works8() {
        assert_eq!(
            process_part1(
                "\
                rgbrgbrgbr
                ?rv
                o??v???y
                ??bg?v??
                ??b?????
                ???"
            ),
            16
        );
    }

    #[test]
    fn part2_works() {
        assert_eq!(
            process_part2(
                "\
            rro??
            ?g
            ?g???
            ??r?????
            ??g?
            ??
            yy?v?o
            ???v
            b?g??
            ?y??v?or
            ????r?o
            ??
            ?????
            ?r??v?r"
            ),
            16
        );
    }
}
