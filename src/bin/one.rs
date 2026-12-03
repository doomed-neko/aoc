use std::collections::HashMap;

fn main() {
    // read the input into an array of integers
    let input = include_str!("./input1.txt")
        .lines()
        .flat_map(|x| x.parse::<usize>())
        .collect::<Vec<usize>>();

    // now we gotta find the top 3 repeating values
    // as they say, if you ever get stuck just throw a hashmap at it
    let mut frequencies = HashMap::<usize, usize>::new();
    input.into_iter().for_each(|x| {
        frequencies.entry(x).and_modify(|x| *x += 1).or_insert(1);
    });
    let mut items = frequencies.into_iter().collect::<Vec<_>>();
    items.sort_unstable_by_key(|&(_, v)| v);
    // okay now we have a list of frequencies for each item ID

    // PART ONE: top 3 frequencies
    println!(
        "{:?}",
        items.iter().rev().take(3).fold(1, |f, &(k, _)| f * k)
    );

    // PART TWO: least 3 frequencies
    println!("{:?}", items.iter().take(3).fold(1, |f, &(k, _)| f * k));
}
