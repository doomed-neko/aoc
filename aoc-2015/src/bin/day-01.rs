fn main() {
    let input = include_str!("./input01.txt").trim();

    let total = input.len();
    let up = input.chars().filter(|&x| x == '(').count();
    let part1 = up - (total - up);
    println!("part1: {part1}");
    let mut part2 = 0;
    for (idx, i) in input.chars().enumerate() {
        if i == '(' {
            part2 += 1;
        } else if i == ')' {
            part2 -= 1;
        }
        if part2 == -1 {
            part2 = idx as i64 + 1;
            break;
        }
    }
    println!("part2: {part2}");
}
