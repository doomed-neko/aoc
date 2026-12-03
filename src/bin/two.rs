use std::collections::HashMap;

//The waypoints appear in a repeating pattern of six colors:
//red (r), orange (o), yellow (y), green (g), blue (b), and violet (v).
//The robot starts at a red waypoint.
//The numbers are the distance from 'r' to the item
static WAYPOINT_SEQUENCE: [(char, u8); 6] =
    [('r', 6), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)];
fn main() {
    let mut ptr = 0usize;
    let hm: HashMap<char, u8> = HashMap::from_iter(WAYPOINT_SEQUENCE);
    let mut input = include_str!("./input2.txt")
        .trim()
        .chars()
        .collect::<Vec<_>>();

    // first loop, add the distance from one char to another for each char in the input
    input
        .iter()
        .fold(0, |ptr, i| ptr + *hm.get(i).unwrap() as usize);
    println!("{ptr}");

    // second loop, sort the instuctions by distance to ensure max distance coverage for current input
    ptr = 0;
    input.sort_by(|x, y| hm.get(x).unwrap().cmp(hm.get(y).unwrap()));
    input.reverse();
    input
        .iter()
        .fold(0, |ptr, i| ptr + *hm.get(i).unwrap() as usize);
    println!("{ptr}");
}
