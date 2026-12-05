/**
 * This whole question is about convert types
 *
 * ascii byte digits to really digits:  b - 48 (0..9)
 * interger to string: i.to_string
 * string to integer: string.parse::<i64>()
 *
 * integer to integer: as
 *
 */
use std::collections::HashSet;

use itertools::Itertools;

#[derive(Debug, Clone, Copy)]
enum Command {
    Num(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Oct,
    Bksp,
}

impl Command {
    fn apply(&self, i: i64) -> i64 {
        match self {
            Self::Num(num) => {
                if i == 0 {
                    return *num as i64;
                }
                let mut string = i.to_string();
                string.push_str(&num.to_string());
                return string.parse::<i64>().unwrap();
            }
            Self::Multiply(num) => return *num as i64 * i,
            Self::Divide(num) => return i / *num as i64,
            Self::Replace(from, to) => {
                let string = i.to_string().replace(&from.to_string(), &to.to_string());
                return string.parse::<i64>().unwrap();
            }
            Self::Oct => {
                return format!("{i:o}").parse::<i64>().unwrap();
            }
            Self::Bksp => {
                let mut string = i.to_string();
                string.pop();
                if string.is_empty() {
                    return 0;
                }
                return string.parse::<i64>().unwrap();
            }
        }
    }

    fn from(s: &[u8]) -> Self {
        println!("{:?}", s);
        assert_eq!(*s.first().unwrap(), b'[');
        assert_eq!(*s.last().unwrap(), b']');

        match s.get(1).unwrap() {
            b'1'..=b'9' => {
                if s.len() > 3 {
                    return Self::Replace(s.get(1).unwrap() - 48, s.get(s.len() - 2).unwrap() - 48);
                } else {
                    return Self::Num(s.get(1).unwrap() - 48);
                }
            }

            b'*' => {
                return Self::Multiply(s.get(2).unwrap() - 48);
            }

            b'/' => {
                return Self::Divide(s.get(2).unwrap() - 48);
            }

            b'o' => {
                return Self::Oct;
            }

            b'b' => {
                return Self::Bksp;
            }

            _ => {
                todo!()
            }
        }
    }
}

fn main() {
    println!("hello world!");
    let mut result: HashSet<i64> = HashSet::new();

    let mut commands: Vec<Command> = Vec::new();
    for raw_command in std::fs::read("data/day5-test.txt")
        .expect("local file")
        .trim_ascii_end()
        .split(|byte| *byte == b' ')
    {
        commands.push(Command::from(raw_command));
    }

    let mut combinations: Vec<Vec<Command>> = vec![];

    for i in 1..=3 {
        combinations.extend(
            (0..i)
                .map(|_| commands.iter().cloned())
                .multi_cartesian_product(),
        );
    }

    // for i in 0..commands.len() {
    //     combinations.push(vec![commands.get(i).unwrap().clone()]);
    //
    //     for j in 0..commands.len() {
    //         combinations.push(vec![
    //             commands.get(i).unwrap().clone(),
    //             commands.get(j).unwrap().clone(),
    //         ]);
    //
    //         for k in 0..commands.len() {
    //             combinations.push(vec![
    //                 commands.get(i).unwrap().clone(),
    //                 commands.get(j).unwrap().clone(),
    //                 commands.get(k).unwrap().clone(),
    //             ])
    //         }
    //     }
    // }

    println!("{}", combinations.len());
    for combination in combinations {
        let mut res: i64 = 0;
        for command in combination {
            res = command.apply(res);
        }
        result.insert(res);
    }

    println!("{}", result.iter().sum::<i64>());
}
