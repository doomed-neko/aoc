fn main() {
    let mut input: Vec<u64> = include_str!("./input02.txt")
        .trim()
        .split(",")
        .flat_map(|x| x.parse::<u64>())
        .collect();
    input[1] = 12;
    input[2] = 2;
    let mut i = 0;
    loop {
        if input[i] == 99 {
            println!("halt");
            break;
        }
        let n1 = input[i + 1];
        let n1 = input[n1 as usize];
        let n2 = input[i + 2];
        let n2 = input[n2 as usize];
        let dd = input[i + 3];
        match input[i] {
            1 => input[dd as usize] = n1 + n2,
            2 => input[dd as usize] = n1 * n2,
            x => panic!("Bad opcode: {x}"),
        }
        i += 4;
    }
    println!("Part1: {}", input[0])
}
