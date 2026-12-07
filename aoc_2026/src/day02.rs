use std::collections::HashMap;

use aoc_lib::{answer::Answer, solution::Solution};

use crate::day02::Waypoint::R;

pub struct Day2;

impl Solution for Day2 {
    fn part_a(&self, input: &[String]) -> Answer {
        Program::parse(input).execute().into()
    }

    fn part_b(&self, input: &[String]) -> Answer {
        let p = Program::parse(input).optimize();
        p.execute().into()
    }
}

const PATTERN: [Waypoint; 6] = [
    Waypoint::R,
    Waypoint::O,
    Waypoint::Y,
    Waypoint::G,
    Waypoint::B,
    Waypoint::V,
];

#[derive(PartialEq, Eq, Clone, Copy, Hash, Debug)]
enum Waypoint {
    R,
    O,
    Y,
    G,
    B,
    V,
}

struct Program {
    instructions: Vec<Waypoint>,
}

impl Program {
    fn parse(input: &[String]) -> Program {
        let instructions = input[0].chars().map(Waypoint::from).collect::<Vec<_>>();
        Program { instructions }
    }

    fn execute(&self) -> usize {
        let mut distance = 0;
        let mut curr = Waypoint::R;
        for &instruction in &self.instructions {
            distance += curr.distance(instruction);
            curr = instruction;
        }
        distance
    }

    fn optimize(&self) -> Program {
        let mut freqs: HashMap<Waypoint, usize> = HashMap::new();
        for &w in &self.instructions {
            *freqs.entry(w).or_insert(0) += 1;
        }
        let mut new = Vec::new();
        let mut curr = Waypoint::R;
        if let Some(&e) = freqs.get(&Waypoint::R) {
            new.extend(std::iter::repeat_n(Waypoint::R, e));
        }
        let _ = freqs.remove(&Waypoint::R);
        loop {
            if freqs.is_empty() {
                break;
            }
            let mut furthest = 0;
            let mut furthest_wp = Waypoint::R;
            for t in PATTERN {
                if t == curr {
                    continue;
                }
                if freqs.contains_key(&t) {
                    let dist = curr.distance(t);
                    if dist > furthest {
                        furthest = dist;
                        furthest_wp = t;
                    }
                }
            }
            curr = furthest_wp;
            new.extend(std::iter::repeat_n(
                furthest_wp,
                *freqs.get(&furthest_wp).unwrap(),
            ));
            let _ = freqs.remove(&furthest_wp);
        }
        Program { instructions: new }
    }
}

impl Waypoint {
    fn pos(&self) -> usize {
        match self {
            Waypoint::R => 0,
            Waypoint::O => 1,
            Waypoint::Y => 2,
            Waypoint::G => 3,
            Waypoint::B => 4,
            Waypoint::V => 5,
        }
    }

    fn distance(&self, other: Waypoint) -> usize {
        let (a, b) = (self.pos(), other.pos());
        if a >= b { 6 - (a - b) } else { b - a }
    }

    fn furthest(&self) -> Waypoint {
        match self {
            R => todo!(),
            Waypoint::O => Waypoint::R,
            Waypoint::Y => Waypoint::O,
            Waypoint::G => Waypoint::Y,
            Waypoint::B => Waypoint::G,
            Waypoint::V => Waypoint::B,
        }
    }
}

impl From<char> for Waypoint {
    fn from(value: char) -> Self {
        match value {
            'r' => Waypoint::R,
            'o' => Waypoint::O,
            'y' => Waypoint::Y,
            'g' => Waypoint::G,
            'b' => Waypoint::B,
            'v' => Waypoint::V,
            _ => unreachable!(),
        }
    }
}

#[cfg(test)]
mod test {
    use aoc_lib::{answer::Answer, input, solution::Solution};

    use super::Day2;

    #[test]
    fn test_a() {
        let input =
            input::read_file(&format!("{}day_02_test_a.txt", crate::FILES_PREFIX_TEST)).unwrap();
        let answer = Day2.part_a(&input);
        assert_eq!(<i32 as Into<Answer>>::into(16), answer);
    }

    #[test]
    fn test_b() {
        let input =
            input::read_file(&format!("{}day_02_test_b.txt", crate::FILES_PREFIX_TEST)).unwrap();
        let answer = Day2.part_b(&input);
        assert_eq!(<i32 as Into<Answer>>::into(32), answer);
    }
}
