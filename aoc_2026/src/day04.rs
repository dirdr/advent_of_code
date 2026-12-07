use std::collections::HashSet;

use aoc_lib::{answer::Answer, solution::Solution};

pub struct Day4;

impl Solution for Day4 {
    fn part_a(&self, input: &[String]) -> Answer {
        input
            .iter()
            .map(|line| Barcode::parse(line).solve())
            .sum::<usize>()
            .into()
    }

    fn part_b(&self, input: &[String]) -> Answer {
        todo!()
    }
}

const ALL_FRAGMENTS: [BarcodeFragmentType; 7] = [
    BarcodeFragmentType::Red,
    BarcodeFragmentType::Orange,
    BarcodeFragmentType::Yellow,
    BarcodeFragmentType::Green,
    BarcodeFragmentType::Blue,
    BarcodeFragmentType::Violet,
    BarcodeFragmentType::Unknown,
];

#[derive(PartialEq, Eq, Hash, Copy, Clone, Debug)]
enum BarcodeFragmentType {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

struct Barcode {
    fragments: Vec<BarcodeFragmentType>,
}

impl Barcode {
    fn parse(line: &str) -> Barcode {
        Barcode {
            fragments: line
                .chars()
                .map(BarcodeFragmentType::from)
                .collect::<Vec<_>>(),
        }
    }

    fn solve(&self) -> usize {
        let mut all: HashSet<Vec<BarcodeFragmentType>> = HashSet::new();
        self.backtrack(&mut all, &mut Vec::new(), 0);
        println!("{:?}", all);

        let mut total = 0;
        for bc in all.iter() {
            let barcode = Barcode {
                fragments: bc.clone(),
            };
            // Safety, we know that the barcode is in final state
            total += barcode.min_instructions_to_reproduce().unwrap();
        }
        total
    }

    fn min_instructions_to_reproduce(&self) -> Option<usize> {
        if self.fragments.contains(&BarcodeFragmentType::Unknown) {
            return None;
        }

        println!("Current fragment : {:?}", self.fragments);

        let n = self.fragments.len();

        let mut seen: HashSet<BarcodeFragmentType> = HashSet::new();
        for (r, curr) in self.fragments.iter().enumerate() {
            if seen.insert(*curr) {
                continue;
            }

            println!("On test un pattern de {}", r);

            let mut flag = true;
            for k in (r..n - r).step_by(r) {
                println!(
                    "On compare {:?} avec {:?}",
                    self.fragments[k..k + r].iter().collect::<Vec<_>>(),
                    self.fragments[k - r..k].iter().collect::<Vec<_>>()
                );
                if self.fragments[k..k + r] != self.fragments[k - r..k] {
                    flag = false;
                    break;
                }
            }
            if flag {
                println!("Pattern trouvé de {:?}", r);
                return Some(r);
            }
        }

        println!("Pattern trouvé de {:?}", n);
        Some(n)
    }

    fn backtrack(
        &self,
        seen: &mut HashSet<Vec<BarcodeFragmentType>>,
        curr: &mut Vec<BarcodeFragmentType>,
        pos: usize,
    ) {
        println!("Pos : {:?}", pos);
        if pos == self.fragments.len() {
            seen.insert(self.fragments.clone());
            return;
        }

        if pos >= self.fragments.len() {
            return;
        }

        if self.fragments[pos] != BarcodeFragmentType::Unknown {
            curr.push(self.fragments[pos]);
            self.backtrack(seen, curr, pos + 1);
        }

        for &frag in &ALL_FRAGMENTS {
            println!("{:?}", curr);
            curr.push(frag);
            Barcode::backtrack(self, seen, curr, pos + 1);
            curr.pop();
        }
    }
}

impl From<char> for BarcodeFragmentType {
    fn from(value: char) -> Self {
        match value {
            'r' => BarcodeFragmentType::Red,
            'o' => BarcodeFragmentType::Orange,
            'y' => BarcodeFragmentType::Yellow,
            'g' => BarcodeFragmentType::Green,
            'b' => BarcodeFragmentType::Blue,
            'v' => BarcodeFragmentType::Violet,
            '?' => BarcodeFragmentType::Unknown,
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
            input::read_file(&format!("{}day_04_test.txt", crate::FILES_PREFIX_TEST)).unwrap();
        let answer = Day4.part_a(&input);
        assert_eq!(<i32 as Into<Answer>>::into(16), answer);
    }

    #[test]
    fn test_b() {
        let input =
            input::read_file(&format!("{}day_04_test.txt", crate::FILES_PREFIX_TEST)).unwrap();
        let answer = Day4.part_b(&input);
        assert_eq!(<i32 as Into<Answer>>::into(6), answer);
    }
}
