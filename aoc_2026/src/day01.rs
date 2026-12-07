use std::collections::HashMap;

use aoc_lib::{answer::Answer, solution::Solution};

pub struct Day1;

impl Solution for Day1 {
    fn part_a(&self, input: &[String]) -> Answer {
        Problem::parse(input).n_common(3, Search::Most).into()
    }

    fn part_b(&self, input: &[String]) -> Answer {
        Problem::parse(input).n_common(3, Search::Least).into()
    }
}

struct Problem {
    freqs: HashMap<u16, usize>,
}

#[derive(PartialEq, Eq)]
enum Search {
    Least,
    Most,
}

impl Problem {
    fn parse(input: &[String]) -> Problem {
        let ids = input
            .iter()
            .map(|line| line.parse::<u16>().unwrap())
            .collect::<Vec<_>>();
        let mut freqs: HashMap<u16, usize> = HashMap::new();
        for &id in &ids {
            *freqs.entry(id).or_insert(0) += 1;
        }
        Problem { freqs }
    }

    fn n_common(&self, n: usize, op: Search) -> u64 {
        let mut els = self.freqs.iter().collect::<Vec<_>>();
        els.sort_unstable_by(|a, b| b.1.cmp(a.1));
        if op == Search::Least {
            els.reverse();
        }
        els.into_iter()
            .take(n)
            .map(|(k, _)| *k as u64)
            .reduce(|acc, e| acc * e)
            .unwrap_or(0)
    }
}

#[cfg(test)]
mod test {
    use aoc_lib::{answer::Answer, input, solution::Solution};

    use super::Day1;

    #[test]
    fn test_a() {
        let input =
            input::read_file(&format!("{}day_01_test.txt", crate::FILES_PREFIX_TEST)).unwrap();
        let answer = Day1.part_a(&input);
        assert_eq!(<i32 as Into<Answer>>::into(186276), answer);
    }

    #[test]
    fn test_b() {
        let input =
            input::read_file(&format!("{}day_01_test.txt", crate::FILES_PREFIX_TEST)).unwrap();
        let answer = Day1.part_b(&input);
        assert_eq!(<i32 as Into<Answer>>::into(193050), answer);
    }
}
