use std::collections::HashMap;
use std::fs::read_to_string;

fn main() {
    let input_filename = "input.txt";

    let mut id_counts = HashMap::<u32, u32>::new();

    for line in read_to_string(input_filename)
        .expect("Failed to read input file")
        .lines()
    {
        let id: u32 = match line.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        match id_counts.get_mut(&id) {
            Some(count) => *count += 1,
            _ => {
                id_counts.insert(id, 1);
            }
        }
    }
    let mut id_counts: Vec<_> = id_counts.iter().collect();
    id_counts.sort_by(|a, b| b.1.cmp(a.1));

    println!(
        "Part 1: {}",
        id_counts[0].0 * id_counts[1].0 * id_counts[2].0
    );

    let n_ids = id_counts.len();
    println!(
        "Part 2: {}",
        id_counts[n_ids - 1].0 * id_counts[n_ids - 2].0 * id_counts[n_ids - 3].0
    );
}
