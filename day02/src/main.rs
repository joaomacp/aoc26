use std::collections::HashMap;
use std::fs::read_to_string;

fn to_num(character: &u8) -> u8 {
    match character {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!("Halt and catch fire."),
    }
}

fn main() {
    let input_filename = "input.txt";

    let mut char_counts = HashMap::<u8, u32>::new();

    let mut current = 0;
    let mut distance = 0;

    for character in read_to_string(input_filename)
        .expect("Failed to read input file")
        .trim()
        .as_bytes()
    {
        let target = to_num(character);

        match char_counts.get_mut(&target) {
            Some(count) => *count += 1,
            _ => {
                char_counts.insert(target, 1);
            }
        }

        let diff = target as i32 - current as i32;
        if diff > 0 {
            distance += diff;
        } else {
            distance += 6 + diff;
        }

        current = target;
    }

    println!("Part 1: {distance}");

    let mut part_2_distance: i32 = 0;

    if char_counts.contains_key(&0) {
        part_2_distance = 6 * char_counts[&0] as i32;
    }

    let mut current = 0;
    let mut i = 5;
    while i > 0 {
        if char_counts.contains_key(&i) {
            let mut dist = i as i32 - current as i32;
            if dist < 0 {
                dist += 6;
            }
            part_2_distance += dist + 6 * (char_counts[&i] as i32 - 1);
            current = i;
        }
        i -= 1;
    }

    println!("Part 2: {part_2_distance}");
}
