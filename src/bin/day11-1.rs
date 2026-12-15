// acc = acc + 48 if acc < 460
// acc = 1538 - acc
// acc = 2109 - acc if acc > 1055
// acc = acc + 513
// acc = acc + -8 if acc > 1554
// acc = 3937 - acc
// acc = 4773 - acc if acc > 2385
// acc = acc + 1 if acc > 2380
// acc = 4765 - acc if acc < 2382
// acc = acc + -1 if acc < 2384
// acc = 4769 - acc if acc < 2385
// acc = acc + -359

fn main() {
    // let mut acc: i64 = 2026;
    let mut acc: i64 = 415;

    for line in std::fs::read_to_string("data/day11-test.txt")
        .expect("")
        .lines()
    {
        let line: Vec<String> = line.split(" ").map(|s| s.to_string()).skip(2).collect();
        println!("{line:?}");

        if line.len() > 3 {
            // check condition first
            let compare: i64 = line.get(6).unwrap().parse().unwrap();
            match line.get(5).unwrap().as_str() {
                ">" => {
                    if acc <= compare {
                        continue;
                    }
                }
                "<" => {
                    if acc >= compare {
                        continue;
                    }
                }
                _ => {
                    panic!("unexpected sign");
                }
            }
        }

        let sign: i64 = match line.get(1).unwrap().as_str() {
            "+" => 1,
            "-" => -1,
            _ => {
                panic!("unable to parse the sign")
            }
        };

        match line.get(0).unwrap().as_str() {
            "acc" => {
                let num: i64 = line.get(2).unwrap().parse().unwrap();
                acc = acc + num * sign;
            }
            _ => {
                let num: i64 = line.get(0).unwrap().parse().unwrap();
                acc = acc * sign + num;
            }
        }
    }

    println!("{acc}");
}
