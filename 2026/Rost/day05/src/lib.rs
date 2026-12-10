use std::collections::HashSet;

#[must_use]
#[allow(clippy::missing_panics_doc)]
pub fn process_part1(input: &str) -> usize {
    let buttons: Vec<Button> = input.split_whitespace().map(Button::parse).collect();
    let mut seen = HashSet::from([0]);

    for _ in 0..3 {
        let next: Vec<usize> = seen
            .iter()
            .flat_map(|&value| buttons.iter().map(move |button| button.press(value)))
            .collect();
        seen.extend(next);
    }

    seen.iter().sum()
}

#[derive(Debug)]
enum Button {
    Number(usize),
    Multiple(usize),
    Divide(usize),
    Convert((usize, usize)),
    Octal,
    Backspace,
}

impl Button {
    fn parse(token: &str) -> Self {
        let content = token.trim_matches(['[', ']']);
        let number = |s: &str| s.parse::<usize>().unwrap();

        match content {
            "bksp" => Self::Backspace,
            "oct" => Self::Octal,
            _ => {
                if let Some((from, to)) = content.split_once("->") {
                    Self::Convert((number(from), number(to)))
                } else if let Some(num) = content.strip_prefix("*") {
                    Self::Multiple(number(num))
                } else if let Some(num) = content.strip_prefix("/") {
                    Self::Divide(number(num))
                } else {
                    Button::Number(number(content))
                }
            }
        }
    }

    fn press(&self, value: usize) -> usize {
        match self {
            Self::Number(num) => value * 10_usize.pow(num.checked_ilog10().unwrap_or(0) + 1) + num,
            Button::Multiple(num) => value * num,
            Button::Divide(num) => value / num,
            Button::Convert((num1, num2)) => value
                .to_string()
                .replace(&num1.to_string(), &num2.to_string())
                .parse()
                .unwrap(),
            Button::Octal => format!("{value:o}").parse::<usize>().unwrap(),
            Button::Backspace => value / 10,
        }
    }
}

#[must_use]
#[allow(clippy::missing_panics_doc)]
pub fn process_part2(input: &str) -> usize {
    let buttons: Vec<Button> = input.split_whitespace().map(Button::parse).collect();
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];

    while let Some(value) = frontier.pop() {
        for button in &buttons {
            let next = button.press(value);
            if next < 10_000 && seen.insert(next) {
                frontier.push(next);
            }
        }
    }

    seen.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_works() {
        assert_eq!(process_part1("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
    }

    #[test]
    fn part2_works() {
        assert_eq!(
            process_part2("[9] [*9] [/2] [1->9] [oct] [bksp]"),
            35_332_647
        );
    }
}
