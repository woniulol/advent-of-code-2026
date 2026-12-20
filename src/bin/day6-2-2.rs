use std::collections::{HashMap, HashSet, VecDeque};

type Map = HashMap<u32, HashSet<u32>>;

fn distance_between(start: u32, end: u32, map: &Map) -> u32 {
    let mut to_explore: VecDeque<u32> = VecDeque::new();
    let mut distance_to: HashMap<u32, u32> = HashMap::new();

    to_explore.push_back(start);
    distance_to.insert(start, 0);

    loop {
        if let Some(distance) = distance_to.get(&end) {
            return *distance;
        }

        if let Some(next_to_explore) = to_explore.pop_front() {
            let possiable_next_dot = map.get(&next_to_explore).unwrap();
            for dot in possiable_next_dot.iter() {
                if distance_to.get(dot).is_none() {
                    distance_to.insert(*dot, distance_to.get(&next_to_explore).unwrap() + 1);
                    to_explore.push_back(*dot);
                }
            }
        } else {
            panic!("cannot find dot: {}", end);
        }
    }
}

fn parse_input() -> Map {
    let mut squares: Map = HashMap::new();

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

    return squares;
}

fn main() {
    let squares = parse_input();
    println!("{}", squares.len());

    let mut corners: HashSet<u32> = HashSet::new();

    for (k, v) in squares.iter() {
        if v.len() == 2 {
            corners.insert(*k);
        }
    }

    let len = squares.len().isqrt();

    'outer: for c in corners.iter() {
        // find the correct rotation and flips
        // can use  one of 1, 2, and 3.
        let mut diagnal: HashSet<u32> = HashSet::new();
        diagnal.insert(*c);
        let distance_c = distance_between(1, *c, &squares);

        for d in corners.iter() {
            let distance_d = distance_between(1, *d, &squares);
            if distance_d + distance_c == (squares.len() * 2) as u32 {
                diagnal.insert(*d);
                break;
            }
        }

        for r in corners.difference(&diagnal).clone() {
            println!("{c}, {r}");

            let distance_c_1 = distance_between(1, *c, &squares);
            let distance_r_1 = distance_between(1, *r, &squares);

            println!("{distance_c_1}, {distance_r_1}");

            let x1: i32 = (len as i32 - distance_r_1 as i32 + distance_c_1 as i32) / 2;
            let y1: i32 = distance_c_1 as i32 - x1;

            println!("x1: {x1}, y1: {y1}");

            let distance_c_2 = distance_between(2, *c, &squares);
            let distance_r_2 = distance_between(2, *r, &squares);
            let x2: i32 = (len as i32 - distance_r_2 as i32 + distance_c_2 as i32) / 2;
            let y2: i32 = distance_c_2 as i32 - x2;
            println!("x2: {x2}, y2: {y2}");

            if (x2 - x1 == 29 - 47) && (y2 - y1 == 59 - 30) {
                println!("found {x1}, {y1}");
                println!("found {x2}, {y2}");

                let distance_c_2026 = distance_between(2026, *c, &squares);
                let distance_r_2026 = distance_between(2026, *r, &squares);
                let x2026: i32 = (len as i32 - distance_r_2026 as i32 + distance_c_2026 as i32) / 2;
                let y2026: i32 = distance_c_2026 as i32 - x2026;
                println!("{}, {}", x2026 + 47 - x1, y2026 + 30 - y1);
                break 'outer;
            }
        }
    }
}
