use std::collections::HashMap;

use aoc_lib::{answer::Answer, solution::Solution};

pub struct Day1;

impl Solution for Day1 {
    fn part_a(&self, input: &[String]) -> Answer {
        todo!()
    }

    fn part_b(&self, input: &[String]) -> Answer {
        todo!()
    }
}

struct Problem {
    ids: Vec<u8>,
}

impl Problem {
    fn parse(input: &[String]) -> Problem {
        let ids = input
            .iter()
            .map(|line| line.parse::<u8>().unwrap())
            .collect::<Vec<_>>();
        Problem { ids }
    }

    fn n_most_common(&self, n: usize) -> Vec<u8> {
        let mut map: HashMap<u8, usize> = HashMap::new();
        for id in self.ids {
            *map.entry(id).or_insert(0) += 1;
        }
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
        assert_eq!(<i32 as Into<Answer>>::into(3), answer);
    }

    #[test]
    fn test_b() {
        let input =
            input::read_file(&format!("{}day_01_test.txt", crate::FILES_PREFIX_TEST)).unwrap();
        let answer = Day1.part_b(&input);
        assert_eq!(<i32 as Into<Answer>>::into(6), answer);
    }
}
