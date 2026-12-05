use std::{collections::HashSet, fmt::Debug};

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Any,
}
impl Color {
    fn from_char(input: char) -> Self {
        match input {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            '?' => Self::Any,
            _ => unreachable!(),
        }
    }
    fn from_str(input: &str) -> Vec<Self> {
        input.chars().map(Self::from_char).collect()
    }
}
impl Debug for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Color::Red => write!(f, "r"),
            Color::Orange => write!(f, "o"),
            Color::Yellow => write!(f, "y"),
            Color::Green => write!(f, "g"),
            Color::Blue => write!(f, "b"),
            Color::Violet => write!(f, "v"),
            Color::Any => write!(f, "?"),
        }
    }
}
fn main() {
    let input = include_str!("./input4.txt")
        .trim()
        .lines()
        .map(Color::from_str)
        .collect::<Vec<_>>();
    let mut instructions = 0;
    // part 1
    'a: for barcode in &input {
        let colors = barcode
            .iter()
            .filter(|c| c != &&Color::Any)
            .cloned()
            .collect::<HashSet<Color>>()
            .len();
        if colors <= 1 {
            instructions += 1;
            continue;
        }
        for l in colors..barcode.len() {
            let mut a = vec![Color::Any; l];
            if barcode.iter().enumerate().all(|(idx, &val)| {
                if a[idx % l] == Color::Any {
                    a[idx % l] = val
                }
                val == Color::Any || val == a[idx % l]
            }) {
                instructions += l;
                continue 'a;
            }
        }
        instructions += barcode.len();
    }
    println!("{instructions}");
    // part 2
    instructions = 0;
    let barcode = input.into_iter().flatten().collect::<Vec<_>>();
    let colors = barcode
        .iter()
        .filter(|c| c != &&Color::Any)
        .cloned()
        .collect::<HashSet<Color>>()
        .len();
    for l in colors..barcode.len() {
        let mut a = vec![Color::Any; l];
        if barcode.iter().enumerate().all(|(idx, &val)| {
            if a[idx % l] == Color::Any {
                a[idx % l] = val
            }
            val == Color::Any || val == a[idx % l]
        }) {
            instructions += l;
            break;
        }
    }
    println!("{instructions}");
}
