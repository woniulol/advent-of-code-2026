use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::HashMap;
use std::fs;

fn main() {
    const NUM_CANDIDATE: usize = 3;

    let mut counter: HashMap<i64, i64> = HashMap::new();
    let mut max_heap: BinaryHeap<(i64, i64)> = BinaryHeap::with_capacity(NUM_CANDIDATE + 1);
    let mut min_heap: BinaryHeap<Reverse<(i64, i64)>> =
        BinaryHeap::with_capacity(NUM_CANDIDATE + 1);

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

    for (key, value) in counter {
        max_heap.push((value, key));
        if max_heap.len() > NUM_CANDIDATE {
            max_heap.pop();
        }

        min_heap.push(Reverse((value, key)));
        if min_heap.len() > NUM_CANDIDATE {
            min_heap.pop();
        }
    }

    let max: i64 = max_heap.into_iter().take(3).map(|(_, key)| key).product();
    let min: i64 = min_heap
        .into_iter()
        .take(3)
        .map(|Reverse((_, key))| key)
        .product();

    println!("{max}, {min}");
}
