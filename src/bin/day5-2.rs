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

#[derive(Debug, Clone, Copy)]
enum Command {
    Num(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Oct,
    Bksp,
}

struct Status {
    i: i64,
    command: Command,
}

impl Status {
    fn new(i: i64, command: Command) -> Self {
        Self { i, command }
    }
}

impl Command {
    fn apply(&self, i: i64) -> i64 {
        let res: i64 = match self {
            Self::Num(num) => {
                if i == 0 {
                    *num as i64
                } else {
                    let mut string = i.to_string();
                    string.push_str(&num.to_string());
                    string.parse::<i64>().unwrap()
                }
            }
            Self::Multiply(num) => *num as i64 * i,
            Self::Divide(num) => i / *num as i64,
            Self::Replace(from, to) => {
                let string = i.to_string().replace(&from.to_string(), &to.to_string());
                string.parse::<i64>().unwrap()
            }
            Self::Oct => format!("{i:o}").parse::<i64>().unwrap(),
            Self::Bksp => {
                let mut string = i.to_string();
                string.pop();
                if string.is_empty() {
                    0
                } else {
                    string.parse::<i64>().unwrap()
                }
            }
        };

        if res.to_string().len() <= 4 {
            return res;
        } else {
            return i;
        }
    }

    fn from(s: &[u8]) -> Self {
        println!("{:?}", s);
        assert_eq!(*s.first().unwrap(), b'[');
        assert_eq!(*s.last().unwrap(), b']');

        match s.get(1).unwrap() {
            b'0'..=b'9' => {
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
    let mut result: HashSet<i64> = HashSet::new();
    let mut commands: Vec<Command> = Vec::new();
    for raw_command in std::fs::read("data/day5.txt")
        .expect("local file")
        .trim_ascii_end()
        .split(|byte| *byte == b' ')
    {
        commands.push(Command::from(raw_command));
    }

    let mut to_explore: Vec<Status> = Vec::new();
    for command in commands.iter().cloned() {
        to_explore.push(Status::new(0, command.clone()))
    }

    while !to_explore.is_empty() {
        let status = to_explore.pop().expect("not empty");
        let res = status.command.apply(status.i);

        if !result.contains(&res) {
            result.insert(res);
            for command in commands.iter().cloned() {
                to_explore.push(Status::new(res, command.clone()))
            }
        }
    }

    println!("{}", result.iter().sum::<i64>());
    println!("{:?}", commands);
}
