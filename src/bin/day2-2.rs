use std::collections::HashMap;

fn get_position(s: u8) -> u32 {
    return match s {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => 999,
    };
}

fn main() {
    let mut distance: u32 = 0;
    let mut counter: HashMap<u8, u32> = HashMap::new();
    let mut steps = std::fs::read("data/day2.txt").unwrap();
    steps.pop();

    for step in steps {
        counter
            .entry(step)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }

    let mut candidates = vec![b'r', b'o', b'y', b'g', b'b', b'v'];
    distance += counter.get(candidates.get(0).unwrap()).unwrap() * 6;
    println!("r: {}", distance);

    let mut prev = b'r';
    while candidates.len() > 1 {
        let next = candidates.pop().unwrap();

        if let Some(count) = counter.get(&next) {
            let next_position = get_position(next);
            let prev_position = get_position(prev);

            if next_position > prev_position {
                distance += next_position - prev_position;
            } else {
                distance += (5 - prev_position) + next_position + 1;
            }

            distance += (count - 1) * 6;
            prev = next;
        } else {
            continue;
        }

        println!("{:?}: {}", str::from_utf8(&[next]), distance);
    }

    println!("{}", distance);
}
