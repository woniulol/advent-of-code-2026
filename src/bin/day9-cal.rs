// | takes 2 microseconds to print.
// - takes 3 microseconds to print.
// F takes 5 microseconds to print.
// 7 takes 7 microseconds to print.
// L takes 11 microseconds to print.
// J takes 13 microseconds to print.

fn main() {
    let mut map: Vec<Vec<char>> = Vec::new();
    for line in std::fs::read_to_string("data/day9-test-cal.txt")
        .expect("local file")
        .lines()
    {
        let line: Vec<char> = line.chars().collect();
        map.push(line);
    }

    let map_len = map.len();
    let vec_len = map.get(0).unwrap().len();

    let mut sum = 0;
    for i in 0..map_len {
        let v = map.get(i).unwrap();

        for j in 0..vec_len {
            let c = v.get(j).unwrap();

            let base: i64 = match c {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            };

            println!("{}, {}, {}", base, i, j);
            sum += base * (1 + i as i64 + j as i64 * 1000);
        }
    }

    println!("{sum}");
}
