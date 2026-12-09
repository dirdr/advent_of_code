use aoc_lib::{answer::Answer, solution::Solution};

pub struct Day4;

impl Solution for Day4 {
    fn part_a(&self, input: &[String]) -> Answer {
        input
            .iter()
            .map(|line| Barcode::parse(line).min_instruction_len())
            .sum::<usize>()
            .into()
    }

    fn part_b(&self, input: &[String]) -> Answer {
        Barcode::parse_single(input).min_instruction_len().into()
    }
}

#[derive(PartialEq, Eq, Hash, Copy, Clone, Debug)]
enum FragmentType {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

struct Barcode {
    frags: Vec<FragmentType>,
}

impl Barcode {
    fn parse(input: &str) -> Self {
        Self {
            frags: input.chars().map(FragmentType::from).collect::<Vec<_>>(),
        }
    }

    fn parse_single(input: &[String]) -> Self {
        Self {
            frags: input
                .join("")
                .chars()
                .map(FragmentType::from)
                .collect::<Vec<_>>(),
        }
    }

    fn min_instruction_len(&self) -> usize {
        let n = self.frags.len();
        for i in 1..=n {
            let mut patt = vec![FragmentType::Unknown; i];
            let mut good = true;
            for j in 0..n {
                let el = patt[j % i];
                if self.frags[j] == FragmentType::Unknown {
                    continue;
                }
                // Happy path, the pattern is free
                if el == FragmentType::Unknown {
                    patt[j % i] = self.frags[j];
                } else {
                    if el != self.frags[j] {
                        good = false;
                        break;
                    }
                }
            }
            if good {
                return i;
            }
        }
        n
    }
}

impl From<char> for FragmentType {
    fn from(value: char) -> Self {
        match value {
            'r' => FragmentType::Red,
            'o' => FragmentType::Orange,
            'y' => FragmentType::Yellow,
            'g' => FragmentType::Green,
            'b' => FragmentType::Blue,
            'v' => FragmentType::Violet,
            '?' => FragmentType::Unknown,
            _ => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use aoc_lib::{answer::Answer, input, solution::Solution};

    use super::Day4;

    #[test]
    fn test_a() {
        let input =
            input::read_file(&format!("{}day_04_test_a.txt", crate::FILES_PREFIX_TEST)).unwrap();
        let answer = Day4.part_a(&input);
        assert_eq!(<i32 as Into<Answer>>::into(16), answer);
    }

    #[test]
    fn test_b() {
        let input =
            input::read_file(&format!("{}day_04_test_b.txt", crate::FILES_PREFIX_TEST)).unwrap();
        let answer = Day4.part_b(&input);
        assert_eq!(<i32 as Into<Answer>>::into(16), answer);
    }
}
