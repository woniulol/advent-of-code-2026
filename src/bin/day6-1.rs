use std::collections::{HashMap, HashSet};

fn main() {
    let mut squares: HashMap<u32, HashSet<u32>> = HashMap::new();

    for line in std::fs::read_to_string("data/day6.txt")
        .expect("localfile")
        .lines()
    {
        let parts: Vec<&str> = line.split("-").collect();
        let key: u32 = parts
            .get(0)
            .expect("not empty")
            .parse::<u32>()
            .expect("std");

        for part in parts.get(1).expect("std").split(",") {
            let new_key = part.parse::<u32>().expect("std");

            let values = squares.entry(key).or_insert(HashSet::new());
            values.insert(new_key);

            let new_key_values = squares.entry(new_key).or_insert(HashSet::new());
            new_key_values.insert(key);
        }
    }

    loop {
        let mut dropped: HashSet<u32> = HashSet::new();

        for (key, values) in squares.iter() {
            if values.len() < 4 {
                dropped.insert(*key);
            }
        }

        for key in dropped.clone() {
            squares.remove(&key);
        }

        if squares.len() == 1 {
            break;
        }

        for (_, value) in squares.iter_mut() {
            for v in dropped.clone() {
                value.remove(&v);
            }
        }
    }

    println!("{squares:?}");
}
