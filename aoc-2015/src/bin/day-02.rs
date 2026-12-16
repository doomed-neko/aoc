fn main() {
    let input = include_str!("./input02.txt")
        .trim()
        .lines()
        .map(|x| {
            x.split("x")
                .flat_map(|x| x.parse::<i64>())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let part1 = input.iter().fold(0, |acc, i| {
        let l = i[0];
        let w = i[1];
        let h = i[2];
        let lw = l * w;
        let wh = w * h;
        let hl = h * l;
        acc + (2 * lw + 2 * wh + 2 * hl) + lw.min(wh.min(hl))
    });
    println!("part1: {part1}");
    let part2 = input.iter().fold(0, |acc, i| {
        let mut i = i.clone();
        i.sort_unstable();
        let l = i[0];
        let w = i[1];
        let h = i[2];
        let x = 2 * l;
        let y = 2 * w;
        let z = l * w * h;
        x + y + z + acc
    });
    println!("part2: {part2}");
}
