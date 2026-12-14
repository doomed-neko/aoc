use std::collections::HashSet;

#[derive(Debug, Clone, Copy)]
enum Command {
    Append(u64),
    Mul(u64),
    Replace(u64, u64),
    Div(u64),
    Oct,
    Backspace,
}
impl Command {
    fn from_str(input: String) -> Self {
        if input.chars().all(|c| c.is_ascii_digit()) {
            Command::Append(input.parse().unwrap())
        } else if let Some(stripped) = input.strip_prefix("*") {
            Command::Mul(stripped.parse().unwrap())
        } else if let Some(stripped) = input.strip_prefix("/") {
            Command::Div(stripped.parse().unwrap())
        } else if input == "oct" {
            Command::Oct
        } else if let Some((from, to)) = input.split_once("->") {
            Command::Replace(from.parse().unwrap(), to.parse().unwrap())
        } else {
            Command::Backspace
        }
    }
    fn execute(&self, counter: &mut u64) {
        let new_val;
        match self {
            Command::Append(u) => new_val = *counter * 10 + u,
            Command::Mul(u) => new_val = *counter * u,
            Command::Div(u) => new_val = *counter / u,
            Command::Oct => new_val = format!("{:o}", counter).parse().unwrap(),
            Command::Backspace => {
                if *counter < 10 {
                    new_val = 0
                } else {
                    new_val = *counter / 10
                }
            }
            Command::Replace(from, to) => {
                new_val = counter
                    .to_string()
                    .replace(&from.to_string(), &to.to_string())
                    .parse()
                    .unwrap()
            }
        }
        if new_val < 10000 {
            *counter = new_val
        }
    }
}

fn main() {
    let input = include_str!("./input5.txt")
        .trim()
        .split(" ")
        .map(|x| x.replace("[", "").replace("]", ""))
        .map(Command::from_str)
        .collect::<Vec<_>>();
    println!("{input:?}");
    let mut hs: HashSet<u64> = HashSet::new();
    hs.insert(0);
    for i in &input {
        let mut c = 0;
        i.execute(&mut c);
        hs.insert(c);
        for j in &input {
            let mut c = 0;
            i.execute(&mut c);
            j.execute(&mut c);
            hs.insert(c);
            for k in &input {
                let mut c = 0;
                i.execute(&mut c);
                j.execute(&mut c);
                k.execute(&mut c);
                hs.insert(c);
            }
        }
    }
    let counter: u64 = hs.iter().sum();
    println!("{counter}");

    // part 2
    let mut changed = true;
    while changed {
        changed = false;
        for j in &input {
            for mut i in hs.clone().into_iter() {
                j.execute(&mut i);
                changed |= hs.insert(i);
            }
        }
    }
    let counter: u64 = hs.iter().sum();
    println!("{counter}");
}
