use aoc_lib::{answer::Answer, solution::Solution};

pub struct Day3;

impl Solution for Day3 {
    fn part_a(&self, input: &[String]) -> Answer {
        todo!()
    }

    fn part_b(&self, input: &[String]) -> Answer {
        todo!()
    }
}

#[cfg(test)]
mod test {
    use aoc_lib::{answer::Answer, input, solution::Solution};

    use super::Day3;

    #[test]
    fn test_a() {
        let input =
            input::read_file(&format!("{}day_03_test.txt", crate::FILES_PREFIX_TEST)).unwrap();
        let answer = Day3.part_a(&input);
        assert_eq!(<i32 as Into<Answer>>::into(5), answer);
    }

    #[test]
    fn test_b() {
        let input =
            input::read_file(&format!("{}day_03_test.txt", crate::FILES_PREFIX_TEST)).unwrap();
        let answer = Day3.part_b(&input);
        assert_eq!(<i32 as Into<Answer>>::into(32), answer);
    }
}
