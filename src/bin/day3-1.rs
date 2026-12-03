fn main() {
    let mut count = 0;
    let mut map: Vec<Vec<u8>> = vec![];
    println!("Hello World!");

    for line in std::fs::read_to_string("data/day3.txt").unwrap().lines() {
        map.push(line.bytes().collect());
    }

    let rows = map.len();
    let cols = map.get(0).unwrap().len();

    for i in 0..rows {
        for j in 0..cols {
            if *map.get(i).unwrap().get(j).unwrap() != b'#' {
                continue;
            }

            for k in j + 1..cols {
                if *map.get(i).unwrap().get(k).unwrap() != b'#' {
                    continue;
                }

                let row = i + k - j;

                if !(row < rows) {
                    continue;
                }

                if *map.get(row).unwrap().get(j).unwrap() != b'#' {
                    continue;
                }

                if *map.get(row).unwrap().get(k).unwrap() != b'#' {
                    continue;
                }

                count += 1;
            }
        }
    }

    println!("{:?}", count);
}
