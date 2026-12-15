use std::collections::{HashMap, vec_deque::VecDeque};

const ROBOT: char = '@';
const SHELTER: char = 'S';
const CRYSTAL: char = '#';
const PATH: char = '.';

const OFFSET: [(isize, isize); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

type Map = Vec<Vec<char>>;

#[derive(Debug, Hash, Eq, PartialEq, Clone, Copy)]
struct Position(usize, usize);

fn search_next_p(cur: &Position, map: &Map) -> Vec<Position> {
    return OFFSET
        .iter()
        .filter_map(|&(x, y)| {
            let next_x = cur.0.checked_add_signed(x)?;
            let next_y = cur.1.checked_add_signed(y)?;

            if *map.get(next_y)?.get(next_x)? == PATH || *map.get(next_y)?.get(next_x)? == SHELTER {
                return Some(Position(next_x, next_y));
            } else {
                return None;
            }
        })
        .collect();
}

fn get_start_p(map: &Map) -> (Option<Position>, Option<Position>) {
    let mut robot: Option<Position> = None;
    let mut shelter: Option<Position> = None;
    for (i, line) in map.iter().enumerate() {
        for (j, c) in line.iter().enumerate() {
            if *c == ROBOT {
                robot = Some(Position(j, i));
            }
            if *c == SHELTER {
                shelter = Some(Position(j, i));
            }
        }
    }
    return (robot, shelter);
}

fn sovle_inner_region(map: &Map) -> usize {
    let (Some(p_robot), Some(p_shelter)) = get_start_p(&map) else {
        panic!("cannot find p_robot or p_shelter")
    };

    let mut to_search: VecDeque<Position> = VecDeque::new();
    to_search.push_back(p_robot.clone());

    let mut step_map: HashMap<Position, usize> = HashMap::new();
    step_map.insert(p_robot.clone(), 0);

    while let Some(from_position) = to_search.pop_front() {
        let from_step = step_map.get(&from_position).expect("").clone();
        let new_positions: Vec<Position> = search_next_p(&from_position, &map)
            .into_iter()
            .filter(|position| !step_map.contains_key(position))
            .collect();
        for p in new_positions {
            step_map.insert(p, from_step + 1);
            to_search.push_back(p);
        }

        if let Some(step) = step_map.get(&p_shelter) {
            return *step;
        }
    }

    panic!("unable to find steps to p_shelter");
}

fn solve_region(map: &Map) -> usize {
    let vec_len = map.get(0).expect("").len();
    let mut section: Vec<usize> = Vec::new();

    'outer: for i in 0..vec_len {
        for line in map.iter() {
            if *line.get(i).unwrap() != CRYSTAL {
                continue 'outer;
            }
        }
        section.push(i);
    }

    println!("{section:?}");

    return section
        .as_slice()
        .windows(2)
        .map(|s| {
            let mut iter = s.iter();
            let left = iter.next().expect("");
            let right = iter.next().expect("");

            let mut inner_region: Map = Vec::new();
            for line in map.iter() {
                inner_region.push(line[*left..=*right].to_vec());
            }

            return sovle_inner_region(&inner_region);
        })
        .sum();
}

fn main() {
    let mut map: Map = Vec::new();
    let mut res: Vec<usize> = Vec::new();

    for line in std::fs::read_to_string("data/day10.txt")
        .expect("local file")
        .lines()
    {
        if line.is_empty() {
            res.push(solve_region(&map));
            map = Vec::new();
            continue;
        }
        map.push(line.chars().collect());
    }
    res.push(solve_region(&map));

    println!("{:?}", res.iter().product::<usize>());
}
