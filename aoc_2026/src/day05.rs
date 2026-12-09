use std::collections::HashSet;

use aoc_lib::{answer::Answer, solution::Solution};

pub struct Day5;

impl Solution for Day5 {
    fn part_a(&self, input: &[String]) -> Answer {
        Microwave::parse(input)
            .can_reach(ExplorationMode::Limited(3))
            .into_iter()
            .sum::<usize>()
            .into()
    }

    fn part_b(&self, input: &[String]) -> Answer {
        Microwave::parse(input)
            .can_reach(ExplorationMode::Unlimited)
            .into_iter()
            .sum::<usize>()
            .into()
    }
}

#[derive(Copy, Clone)]
enum ExplorationMode {
    Limited(usize),
    Unlimited,
}

#[derive(Copy, Clone)]
enum Button {
    Append(usize),
    Mul(usize),
    Div(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

struct Microwave {
    buttons: Vec<Button>,
}

impl Microwave {
    fn parse(input: &[String]) -> Self {
        Self {
            buttons: input[0]
                .split_whitespace()
                .map(Button::parse)
                .collect::<Vec<_>>(),
        }
    }

    fn can_reach(&mut self, exploration_mode: ExplorationMode) -> Vec<usize> {
        let mut seen = HashSet::new();
        fn dfs(
            buttons: &Vec<Button>,
            seen: &mut HashSet<usize>,
            press: usize,
            curr: usize,
            exploration_mode: ExplorationMode,
        ) {
            if seen.contains(&curr) {
                return;
            }

            match exploration_mode {
                ExplorationMode::Limited(p) => {
                    if press == p + 1 {
                        return;
                    }
                }
                ExplorationMode::Unlimited => (),
            }

            if digit_count(curr) > 4 {
                return;
            }

            seen.insert(curr);

            for &button in buttons {
                dfs(
                    buttons,
                    seen,
                    press + 1,
                    button.press(curr),
                    exploration_mode,
                )
            }
        }
        dfs(&self.buttons, &mut seen, 0, 0, exploration_mode);
        seen.into_iter().collect::<Vec<_>>()
    }
}

impl Button {
    fn parse(input: &str) -> Self {
        let inner = input
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
            .expect("invalid button patterd");

        if let Some(n) = inner.strip_prefix('*') {
            return Button::Mul(n.parse::<usize>().unwrap());
        }

        if let Some(n) = inner.strip_prefix('/') {
            return Button::Div(n.parse::<usize>().unwrap());
        }

        if let Some((a, b)) = inner.split_once("->") {
            return Button::Replace(a.parse::<usize>().unwrap(), b.parse::<usize>().unwrap());
        }

        if inner.contains("oct") {
            return Button::Oct;
        }

        if inner.contains("bksp") {
            return Button::Bksp;
        }

        Button::Append(inner.parse::<usize>().unwrap())
    }

    fn press(self, curr: usize) -> usize {
        match self {
            Button::Append(a) if curr == 0 => a,
            Button::Append(a) => curr * 10usize.pow(digit_count(a)) + a,
            Button::Mul(a) => curr * a,
            Button::Div(a) => curr / a,
            Button::Replace(a, b) => curr
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .unwrap(),
            Button::Oct => format!("{curr:o}").parse().unwrap(),
            Button::Bksp => curr / 10,
        }
    }
}

fn digit_count(n: usize) -> u32 {
    n.checked_ilog10().unwrap_or(0) + 1
}

#[cfg(test)]
mod test {
    use aoc_lib::{answer::Answer, input, solution::Solution};

    use super::Day5;

    #[test]
    fn test_a() {
        let input =
            input::read_file(&format!("{}day_05_test.txt", crate::FILES_PREFIX_TEST)).unwrap();
        let answer = Day5.part_a(&input);
        assert_eq!(<i32 as Into<Answer>>::into(4268), answer);
    }

    #[test]
    fn test_b() {
        let input =
            input::read_file(&format!("{}day_05_test.txt", crate::FILES_PREFIX_TEST)).unwrap();
        let answer = Day5.part_b(&input);
        assert_eq!(<i32 as Into<Answer>>::into(35332647), answer);
    }
}
