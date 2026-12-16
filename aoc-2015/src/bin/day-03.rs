use std::collections::HashSet;

fn main() {
    let input = include_str!("./input03.txt").trim();
    let mut pos = (0, 0);
    let mut hm = HashSet::<(i32, i32)>::new();
    hm.insert(pos);
    for i in input.chars() {
        let delta = match i {
            '^' => (0, 1),
            'v' => (0, -1),
            '>' => (1, 0),
            '<' => (-1, 0),
            _ => unreachable!(),
        };
        pos.0 += delta.0;
        pos.1 += delta.1;
        hm.insert(pos);
    }
    let part1 = hm.len();
    println!("part1: {part1}");

    hm.clear();
    let mut pos_robo = (0, 0);
    let mut pos_santa = (0, 0);
    hm.insert(pos_santa);
    hm.insert(pos_robo);
    for (idx, i) in input.chars().enumerate() {
        let delta = match i {
            '^' => (0, 1),
            'v' => (0, -1),
            '>' => (1, 0),
            '<' => (-1, 0),
            _ => unreachable!(),
        };
        if idx % 2 == 0 {
            pos_santa.0 += delta.0;
            pos_santa.1 += delta.1;
            hm.insert(pos_santa);
        } else {
            pos_robo.0 += delta.0;
            pos_robo.1 += delta.1;
            hm.insert(pos_robo);
        }
    }
    let part2 = hm.len();
    println!("part2: {part2}");
}
