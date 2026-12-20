// we have dot 1, 2, 3 and we know the coord for three and we know the steps between
// each dot to dot 2026. We can then use bfs to get the distance between 3 dots to that dot.
// so that locate the position of dot 2026 by drawing three circles.a
//
// Sadly, there are multiple dots that are satisfied with such a criteria.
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

fn possible_dots_on_distance(start: (u32, u32), distance: u32) -> HashSet<(u32, u32)> {
    let mut dots: HashSet<(u32, u32)> = HashSet::new();
    for i in 0..=distance {
        let j = distance.abs_diff(i);
        if let Some(x) = start.0.checked_add(i) {
            if let Some(y) = start.1.checked_add(j) {
                dots.insert((x, y));
            }
            if let Some(y) = start.1.checked_sub(j) {
                dots.insert((x, y));
            }
        }
        if let Some(x) = start.0.checked_sub(i) {
            if let Some(y) = start.1.checked_add(j) {
                dots.insert((x, y));
            }
            if let Some(y) = start.1.checked_sub(j) {
                dots.insert((x, y));
            }
        }
    }
    return dots;
}

fn main() {
    let mut squares: Map = HashMap::new();

    for line in std::fs::read_to_string("data/day6.txt")
        // for line in std::fs::read_to_string("data/day6-test.txt")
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

    println!("{}", squares.len());

    // let distance1 = distance_between(680, 1, &squares);
    // let distance2 = distance_between(680, 2, &squares);
    // let distance3 = distance_between(680, 3, &squares);

    // println!("{}", distance1);
    // println!("{}", distance2);
    // println!("{}", distance3);

    // let dots1 = possible_dots_on_distance((47, 30), distance1);
    // let dots2 = possible_dots_on_distance((29, 59), distance2);
    // let dots3 = possible_dots_on_distance((56, 35), distance3);

    // println!("{:?}", dots1);
    // println!("{:?}", dots2);
    // println!("{:?}", dots3);

    // let center_candidate = dots1
    //     .intersection(&dots2)
    //     .into_iter()
    //     .cloned()
    //     .collect::<HashSet<(u32, u32)>>()
    //     .intersection(&dots3)
    //     .into_iter()
    //     .cloned()
    //     .collect::<HashSet<(u32, u32)>>();

    // println!("{center_candidate:?}");

    // let distance1 = distance_between(3, 6, &squares);
    // let distance2 = distance_between(7, 6, &squares);
    // let distance3 = distance_between(9, 6, &squares);
    //
    // let distance1 = distance_between(3, 6, &squares);
    // let distance2 = distance_between(7, 6, &squares);
    // let distance3 = distance_between(9, 6, &squares);

    // println!("{distance1}");
    // println!("{distance2}");
    // println!("{distance3}");
    //
    // The light with ID 1 goes at coordinates 47,30.
    // The light with ID 2 goes at coordinates 29,59.
    // The light with ID 3 goes at coordinates 56,35.
    // for candidate in center_candidate {
    //     let dots1 = possible_dots_on_distance((47, 30), distance_between(1, 2026, &squares));
    //     let dots2 = possible_dots_on_distance((29, 59), distance_between(2, 2026, &squares));
    //     let dots3 = possible_dots_on_distance((56, 35), distance_between(3, 2026, &squares));
    //     // let dots4 = possible_dots_on_distance(candidate, distance_between(680, 2026, &squares));
    //     let dots = dots1
    //         .intersection(&dots2)
    //         .into_iter()
    //         .cloned()
    //         .collect::<HashSet<(u32, u32)>>()
    //         .intersection(&dots3)
    //         .into_iter()
    //         .cloned()
    //         .collect::<HashSet<(u32, u32)>>();
    //     // .intersection(&dots4)
    //     // .into_iter()
    //     // .cloned()
    //     // .collect::<HashSet<(u32, u32)>>();
    //     println!("possible: {dots:?}");
    // }

    let dots1 = possible_dots_on_distance((30, 47), distance_between(1, 680, &squares));
    let dots2 = possible_dots_on_distance((59, 29), distance_between(2, 680, &squares));
    let dots3 = possible_dots_on_distance((35, 56), distance_between(3, 680, &squares));
    let dots = dots1
        .intersection(&dots2)
        .into_iter()
        .cloned()
        .collect::<HashSet<(u32, u32)>>()
        .intersection(&dots3)
        .into_iter()
        .cloned()
        .collect::<HashSet<(u32, u32)>>();

    // let dots4 = possible_dots_on_distance((20, 20), distance_between(680, 2026, &squares));
    // let dots4 = possible_dots_on_distance((21, 21), distance_between(680, 2026, &squares));

    // let dots1 = possible_dots_on_distance((11, 20), distance_between(1, 7, &squares));
    // let dots2 = possible_dots_on_distance((10, 22), distance_between(2, 7, &squares));
    // let dots3 = possible_dots_on_distance((12, 20), distance_between(3, 7, &squares));
    // let dots3 = possible_dots_on_distance((56, 35), distance_between(3, 2026, &squares));
    // let dots4 = possible_dots_on_distance((20, 20), distance_between(680, 2026, &squares));

    // let mut vec = dots4.iter().cloned().collect::<Vec<(u32, u32)>>();
    // vec.sort_unstable();
    // println!("{dots1:?}");
    //

    println!("{dots:?}");
    // println!("{}", squares.len());

    // for (k, v) in squares {
    //     println!("{} - {:?}", k, v);
    // }
}
