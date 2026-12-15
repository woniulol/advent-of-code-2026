#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Range {
    min: i64,
    max: i64,
}

impl Range {
    fn new(a: i64, b: i64) -> Self {
        Self {
            min: a.min(b),
            max: a.max(b),
        }
    }
}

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
    let mut acc: Range = Range::new(2026, 2026);
    let mut acceptable_range: Vec<Range> = Vec::new();
    acceptable_range.push(acc);

    for line in std::fs::read_to_string("data/day11.txt")
        .expect("")
        .lines()
        .rev()
    {
        let line: Vec<String> = line.split(" ").map(|s| s.to_string()).skip(2).collect();
        println!("{line:?}");
        let mut new_nums: Vec<Range> = Vec::new();

        // no if condition check
        if line.len() == 3 {
            for mut acc in acceptable_range.iter().cloned() {
                let sign: i64 = get_sign(&line);
                match line.get(0).unwrap().as_str() {
                    "acc" => {
                        let num: i64 = line.get(2).unwrap().parse().unwrap();
                        acc = Range::new(acc.min - num * sign, acc.max - num * sign)
                    }
                    _ => {
                        let num: i64 = line.get(0).unwrap().parse().unwrap();
                        acc = Range::new((acc.min - num) * sign, (acc.max - num) * sign)
                    }
                }
                new_nums.push(acc);
            }
        } else {
            for acc in acceptable_range.iter().cloned() {
                let mut new_acc = acc;
                let sign: i64 = get_sign(&line);
                match line.get(0).unwrap().as_str() {
                    "acc" => {
                        let num: i64 = line.get(2).unwrap().parse().unwrap();
                        new_acc = Range::new(acc.min - num * sign, acc.max - num * sign)
                    }
                    _ => {
                        let num: i64 = line.get(0).unwrap().parse().unwrap();
                        new_acc = Range::new((acc.min - num) * sign, (acc.max - num) * sign)
                    }
                }
                // check whether the original value meets the condition
                let compare: i64 = line.get(6).unwrap().parse().unwrap();
                match line.get(5).unwrap().as_str() {
                    ">" => {
                        if acc.max <= compare {
                            new_nums.push(acc);
                        } else if acc.min <= compare {
                            new_nums.push(Range::new(acc.min, compare));
                        }
                        if new_acc.min > compare {
                            new_nums.push(new_acc);
                        } else if new_acc.max > compare {
                            new_nums.push(Range::new(compare + 1, new_acc.max));
                        }
                    }
                    "<" => {
                        if acc.min >= compare {
                            new_nums.push(acc);
                        } else if acc.max >= compare {
                            new_nums.push(Range::new(compare, acc.max));
                        }
                        if new_acc.max < compare {
                            new_nums.push(new_acc);
                        } else if new_acc.min < compare {
                            new_nums.push(Range::new(new_acc.min, compare - 1));
                        }
                    }
                    _ => {
                        panic!("unexpected sign");
                    }
                }
            }
        }

        let mut merged_range: Vec<Range> = Vec::new();
        new_nums.sort_unstable();
        let mut last = new_nums.pop().unwrap();
        while let Some(next) = new_nums.pop() {
            if last.min <= next.max + 1 {
                last = Range::new(last.min.min(next.min), last.max);
            } else {
                merged_range.push(last);
                last = next;
            }
        }
        merged_range.push(last);

        // println!("{merged_range:?}");
        acceptable_range = merged_range;
    }

    let res: i64 = acceptable_range
        .iter()
        .map(|range| range.max - range.min + 1)
        .sum();

    println!("{}", res);
}
