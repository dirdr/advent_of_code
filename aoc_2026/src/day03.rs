use std::collections::HashSet;

use aoc_lib::{answer::Answer, solution::Solution};

pub struct Day3;

impl Solution for Day3 {
    fn part_a(&self, input: &[String]) -> Answer {
        Map::parse(input).count_squares(SquareKind::Aligned).into()
    }

    fn part_b(&self, input: &[String]) -> Answer {
        Map::parse(input).count_squares(SquareKind::Any).into()
    }
}

#[derive(PartialEq, Eq, Hash, Debug)]
struct Point {
    x: i64,
    y: i64,
}

#[derive(PartialEq, Eq, Hash, Debug)]
struct Vector {
    x: i64,
    y: i64,
}

#[derive(PartialEq, Eq)]
enum SquareKind {
    Aligned,
    Any,
}

struct Map {
    trees: HashSet<Point>,
}

impl Point {
    fn translate(&self, vec: &Vector) -> Point {
        Point {
            x: self.x + vec.x,
            y: self.y + vec.y,
        }
    }
}

impl Vector {
    fn from_points(a: &Point, b: &Point) -> Vector {
        Vector {
            x: b.x - a.x,
            y: b.y - a.y,
        }
    }
    fn rotate_90_clockwise(&self) -> Vector {
        Vector {
            x: self.y,
            y: -self.x,
        }
    }
}

impl Map {
    fn parse(input: &[String]) -> Map {
        let mut trees: HashSet<Point> = HashSet::new();
        for (i, line) in input.iter().enumerate() {
            for (j, c) in line.chars().enumerate() {
                if c == '#' {
                    trees.insert(Point {
                        x: j as i64,
                        y: i as i64,
                    });
                }
            }
        }
        Map { trees }
    }

    fn count_squares(&self, square_kind: SquareKind) -> usize {
        let mut count = 0;
        for b in &self.trees {
            for a in &self.trees {
                if a == b {
                    continue;
                }

                let ab = Vector::from_points(a, b);

                if square_kind == SquareKind::Aligned && ab.x != 0 && ab.y != 0 {
                    continue;
                }

                let ad = ab.rotate_90_clockwise();

                let c = b.translate(&ad);
                let d = a.translate(&ad);

                if self.trees.contains(&c) && self.trees.contains(&d) {
                    count += 1;
                }
            }
        }
        count / 4
    }
}

#[cfg(test)]
mod test {
    use aoc_lib::{answer::Answer, input, solution::Solution};

    use super::Day3;

    #[test]
    fn test_a() {
        let input =
            input::read_file(&format!("{}day_03_test_a.txt", crate::FILES_PREFIX_TEST)).unwrap();
        let answer = Day3.part_a(&input);
        assert_eq!(<i32 as Into<Answer>>::into(5), answer);
    }

    #[test]
    fn test_b() {
        let input =
            input::read_file(&format!("{}day_03_test_b.txt", crate::FILES_PREFIX_TEST)).unwrap();
        let answer = Day3.part_b(&input);
        assert_eq!(<i32 as Into<Answer>>::into(6), answer);
    }
}
