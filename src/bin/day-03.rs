use std::collections::HashSet;

fn main() {
    let trees: HashSet<(isize, isize)> = include_str!("./input3.txt")
        .trim()
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars().enumerate().filter_map(move |(x, ch)| {
                if ch == '#' {
                    Some((x as isize, y as isize))
                } else {
                    None
                }
            })
        })
        .collect();
    let mut squares = 0;

    for &(x1, y1) in &trees {
        for &(x2, y2) in &trees {
            let (dx, dy) = (x2 - x1, y2 - y1);
            if dx > 0 && dy >= 0 {
                let c = (x1 - dy, y1 + dx);
                let d = (x2 - dy, y2 + dx);
                if trees.contains(&c) && trees.contains(&d) {
                    squares += 1;
                }
            }
        }
    }
    println!("{squares}");
}
