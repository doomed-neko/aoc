fn main() {
    let input = include_str!("./input01.txt")
        .trim()
        .lines()
        .flat_map(|x| x.parse::<i64>())
        .collect::<Vec<_>>();

    let part1 = input.iter().map(|&x| x / 3 - 2).sum::<i64>();
    println!("Part 1: {part1}");
    let part2 = input.iter().map(|&x| calc_fuel(x)).sum::<i64>();
    println!("Part 2: {part2}");
}

fn calc_fuel(mass: i64) -> i64 {
    let fuel = mass / 3 - 2;
    if fuel <= 0 { 0 } else { fuel + calc_fuel(fuel) }
}
