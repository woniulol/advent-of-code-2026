fn get_sign(line: &Vec<String>) -> i64 {
    return match line.get(1).unwrap().as_str() {
        "+" => 1,
        "-" => -1,
        _ => {
            panic!("unable to parse the sign")
        }
    };
}

fn main() {
    let mut acc: i64 = 2026;
    let mut acceptable_num: Vec<i64> = Vec::new();
    acceptable_num.push(acc);

    for line in std::fs::read_to_string("data/day11.txt")
        .expect("")
        .lines()
        .rev()
    {
        let line: Vec<String> = line.split(" ").map(|s| s.to_string()).skip(2).collect();
        println!("{line:?}");
        let mut new_nums: Vec<i64> = Vec::new();

        // no if condition check
        if line.len() == 3 {
            for mut acc in acceptable_num.iter().cloned() {
                let sign: i64 = get_sign(&line);
                match line.get(0).unwrap().as_str() {
                    "acc" => {
                        let num: i64 = line.get(2).unwrap().parse().unwrap();
                        acc = acc - num * sign;
                    }
                    _ => {
                        let num: i64 = line.get(0).unwrap().parse().unwrap();
                        acc = (acc - num) * sign;
                    }
                }
                new_nums.push(acc);
            }
        } else {
            for acc in acceptable_num.iter().cloned() {
                let mut new_acc = acc;
                let sign: i64 = get_sign(&line);
                match line.get(0).unwrap().as_str() {
                    "acc" => {
                        let num: i64 = line.get(2).unwrap().parse().unwrap();
                        new_acc = acc - num * sign;
                    }
                    _ => {
                        let num: i64 = line.get(0).unwrap().parse().unwrap();
                        new_acc = (acc - num) * sign;
                    }
                }
                // check whether the original value meets the condition
                let compare: i64 = line.get(6).unwrap().parse().unwrap();
                match line.get(5).unwrap().as_str() {
                    ">" => {
                        if acc <= compare {
                            new_nums.push(acc);
                        }
                        if new_acc > compare {
                            new_nums.push(new_acc);
                        }
                    }
                    "<" => {
                        if acc >= compare {
                            new_nums.push(acc);
                        }
                        if new_acc < compare {
                            new_nums.push(new_acc);
                        }
                    }
                    _ => {
                        panic!("unexpected sign");
                    }
                }
            }
        }

        acceptable_num = new_nums;
    }
    println!("{}", acceptable_num.len());
}
