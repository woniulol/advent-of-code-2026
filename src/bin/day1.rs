use std::collections::HashMap;
use std::fs;

fn main() {
    let mut counter: HashMap<i64, i64> = HashMap::new();

    for str in fs::read_to_string("data/day1.txt")
        .expect("local file")
        .split('\n')
    {
        if str == "" {
            continue;
        }

        let i = str.parse().unwrap();
        counter.entry(i).and_modify(|v| *v += 1).or_insert(1);
    }

    let mut keys: Vec<_> = counter.keys().cloned().collect();
    keys.sort_unstable_by(|x, y| counter.get(x).unwrap().cmp(counter.get(y).unwrap()));
    println!("Least often: {}", keys.iter().take(3).product::<i64>());

    keys.reverse();
    println!("Most often: {}", keys.iter().take(3).product::<i64>());
}
