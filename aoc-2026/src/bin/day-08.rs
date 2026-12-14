fn main() {
    let input: Vec<_> = include_str!("./input8.txt")
        .split_ascii_whitespace()
        .collect();

    let seed = input[1].chars().collect::<Vec<char>>();
    let from = input[4].parse::<usize>().unwrap() - 1;
    let len = input[7].parse::<usize>().unwrap();
    let to = from + len;

    let password = (from..to).map(|x| letter(&seed, x)).collect::<String>();
    println!("Part 1: {password}");

    let from = from + 100000000000000;
    let to = from + len;
    let password = (from..to).map(|x| letter(&seed, x)).collect::<String>();
    println!("Part 2: {password}");
}
fn letter(seed: &[char], mut i: usize) -> char {
    let size = seed.len();

    while i >= size {
        i -= size;

        let n = (1 + 8 * i).isqrt().div_ceil(2);
        let sum = n * (n - 1) / 2;

        i = 2 * (n - 1) - (i - sum);
    }

    seed[i]
}
