use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy)]
enum Moves {
    Up(i64),
    Down(i64),
    Left(i64),
    Right(i64),
}
impl Moves {
    fn from_str(input: &str) -> Self {
        match input.chars().next().unwrap() {
            'U' => Self::Up(input[1..].parse().unwrap()),
            'D' => Self::Down(input[1..].parse().unwrap()),
            'L' => Self::Left(input[1..].parse().unwrap()),
            'R' => Self::Right(input[1..].parse().unwrap()),
            _ => unreachable!(),
        }
    }
    fn apply(self, mut pos: (i64, i64), hs: &mut HashSet<(i64, i64)>) -> (i64, i64) {
        match self {
            Moves::Up(x) => {
                for i in pos.1..(pos.1 + x) {
                    let a = (pos.0, i);
                    hs.insert(a);
                }
                pos.1 += x
            }
            Moves::Down(x) => {
                for i in (pos.1 - x)..pos.1 {
                    let a = (pos.0, i);
                    hs.insert(a);
                }
                pos.1 -= x
            }
            Moves::Left(x) => {
                for i in (pos.0 - x)..pos.0 {
                    let a = (i, pos.1);
                    hs.insert(a);
                }
                pos.0 -= x
            }
            Moves::Right(x) => {
                for i in pos.0..pos.0 + x {
                    let a = (i, pos.1);
                    hs.insert(a);
                }
                pos.0 += x
            }
        }
        pos
    }
}
fn main() {
    let mut input = include_str!("./input03.txt")
        .trim()
        .lines()
        .map(|line| line.split(",").map(Moves::from_str).collect::<Vec<Moves>>());
    let line1 = input.next().unwrap();
    let line2 = input.next().unwrap();
    let mut points = HashSet::new();
    let mut intersections = HashSet::new();
    let mut point = (0, 0);
    for i in line1 {
        let current_point = i.apply(point, &mut points);
        point = current_point;
    }
    points.remove(&(0, 0));
    let mut point = (0, 0);
    let mut p2 = HashSet::new();
    for i in line2 {
        let current_point = i.apply(point, &mut p2);
        point = current_point;
    }
    p2.remove(&(0, 0));
    for i in p2 {
        if points.contains(&i) {
            intersections.insert(i);
        }
    }
    println!(
        "{:?}",
        intersections
            .into_iter()
            .map(|x| x.0.abs() + x.1.abs())
            .min()
    );
}
