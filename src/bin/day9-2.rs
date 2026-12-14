// # is an obstruction; no traces can pass through this tile.
// . is a damaged trace. A trace clearly was supposed to be here, but you can't tell what shape it needs to be.
// | is a vertical trace. It connects to the tiles above and below it.
// - is a horizontal trace. It connects to its left and right.
// The last four types of tiles are all corner-shaped traces:
// F connects to the tile below it and the tile to the right.
// 7 connects to the tile below it and the tile to the left.
// L connects to the tile above it and the tile to the right.
// J connects to the tile above it and the tile to the left.

fn must_go_down(c: &char) -> bool {
    match c {
        'L' | '|' | 'J' => {
            return true;
        }
        _ => {
            return false;
        }
    }
}

// fn can_go_down(c: &char) -> bool {
//     match c {
//         'L' | '|' | 'J' | '.' => {
//             return true;
//         }
//         _ => {
//             return false;
//         }
//     }
// }

fn cannot_go_down(c: &char) -> bool {
    match c {
        '-' | '#' | 'F' | '7' => {
            return true;
        }
        _ => {
            return false;
        }
    }
}

fn must_go_top(c: &char) -> bool {
    match c {
        'F' | '|' | '7' => {
            return true;
        }
        _ => {
            return false;
        }
    }
}

// fn can_go_top(c: &char) -> bool {
//     match c {
//         'F' | '|' | '7' | '.' => {
//             return true;
//         }
//         _ => {
//             return false;
//         }
//     }
// }

fn cannot_go_top(c: &char) -> bool {
    match c {
        '-' | '#' | 'J' | 'L' => {
            return true;
        }
        _ => {
            return false;
        }
    }
}

fn must_go_left(c: &char) -> bool {
    match c {
        'F' | '-' | 'L' => {
            return true;
        }
        _ => {
            return false;
        }
    }
}

// fn can_go_left(c: &char) -> bool {
//     match c {
//         'F' | '-' | 'L' | '.' => {
//             return true;
//         }
//         _ => {
//             return false;
//         }
//     }
// }

fn cannot_go_left(c: &char) -> bool {
    match c {
        '|' | '#' | 'J' | '7' => {
            return true;
        }
        _ => {
            return false;
        }
    }
}

fn must_go_right(c: &char) -> bool {
    match c {
        'J' | '-' | '7' => {
            return true;
        }
        _ => {
            return false;
        }
    }
}

fn cannot_go_right(c: &char) -> bool {
    match c {
        '|' | '#' | 'F' | 'L' => {
            return true;
        }
        _ => {
            return false;
        }
    }
}

fn solve_corner(map: &mut Vec<Vec<char>>) {
    let map_len = map.len();
    let line0 = map.get_mut(0).unwrap();
    let vec_len = line0.len();
    if let Some(c) = line0.get_mut(0) {
        if *c == '.' {
            *c = 'F';
        }
    }
    if let Some(c) = line0.get_mut(vec_len - 1) {
        if *c == '.' {
            *c = '7';
        }
    }
    let line_last = map.get_mut(map_len - 1).unwrap();
    if let Some(c) = line_last.get_mut(0) {
        if *c == '.' {
            *c = 'L';
        }
    }
    if let Some(c) = line_last.get_mut(vec_len - 1) {
        if *c == '.' {
            *c = 'J';
        }
    }
}

fn main() {
    let mut map: Vec<Vec<char>> = Vec::new();
    for line in std::fs::read_to_string("data/day9-test2.txt")
        .expect("local file")
        .lines()
    {
        let line: Vec<char> = line.chars().collect();
        map.push(line);
    }

    solve_corner(&mut map);

    let map_len = map.len();
    let mut map_cloned = map.clone();
    let vec_len = map.get(0).unwrap().len();

    let mut count = 0;
    while count <= 1000 {
        count += 1;
        for i in 0..map_len {
            let v = map.get_mut(i).unwrap();
            let mut v_cloned = v.clone();

            for j in 0..vec_len {
                let c = v.get_mut(j).unwrap();

                if *c != '.' {
                    continue;
                }

                let mut top = &'#';
                let mut down = &'#';
                let mut left = &'#';
                let mut right = &'#';

                if i > 0 {
                    top = map_cloned.get(i - 1).unwrap().get(j).unwrap();
                }

                if i < map_len - 1 {
                    down = map_cloned.get(i + 1).unwrap().get(j).unwrap();
                }

                if j > 0 {
                    left = v_cloned.get(j - 1).unwrap();
                }

                if j < vec_len - 1 {
                    right = v_cloned.get(j + 1).unwrap();
                }

                // if i == 0 && j == 1 {
                //     println!("{c}");
                //     println!("{top}");
                //     println!("{down}");
                //     println!("{left}");
                //     println!("{right}");
                // }

                if must_go_top(top) {
                    if must_go_down(down) {
                        *c = '|';
                        continue;
                    }
                    if must_go_left(left) {
                        *c = 'J';
                        continue;
                    }
                    if must_go_right(right) {
                        *c = 'L';
                        continue;
                    }
                    if cannot_go_down(down) {
                        if cannot_go_left(left) && !cannot_go_right(right) {
                            *c = 'L';
                            continue;
                        }
                        if cannot_go_right(right) && !cannot_go_left(left) {
                            *c = 'J';
                            continue;
                        }
                    }
                    if cannot_go_left(left) {
                        if cannot_go_right(right) && !cannot_go_down(down) {
                            *c = '|';
                            continue;
                        }
                    }
                }

                if must_go_down(down) {
                    if must_go_left(left) {
                        *c = '7';
                        continue;
                    }
                    if must_go_right(right) {
                        *c = 'F';
                        continue;
                    }
                    if cannot_go_top(top) {
                        if cannot_go_left(left) && !cannot_go_right(right) {
                            *c = 'F';
                            continue;
                        }
                        if cannot_go_right(right) && !cannot_go_left(left) {
                            *c = '7';
                            continue;
                        }
                    }
                    if cannot_go_left(left) {
                        if cannot_go_right(right) && !cannot_go_top(top) {
                            *c = '|';
                            continue;
                        }
                    }
                }
                if must_go_left(left) {
                    if must_go_right(right) {
                        *c = '-';
                        continue;
                    }
                    if cannot_go_top(top) {
                        if cannot_go_down(down) && !cannot_go_right(right) {
                            *c = '-';
                            continue;
                        }
                        if cannot_go_right(right) && !cannot_go_down(down) {
                            *c = '7';
                            continue;
                        }
                    }
                    if cannot_go_down(down) {
                        if cannot_go_right(right) && !cannot_go_top(top) {
                            *c = 'J';
                            continue;
                        }
                    }
                }
                if must_go_right(right) {
                    if cannot_go_top(top) {
                        if cannot_go_down(down) && !cannot_go_left(left) {
                            *c = '-';
                            continue;
                        }
                        if cannot_go_left(left) && !cannot_go_down(down) {
                            *c = 'F';
                            continue;
                        }
                    }
                    if cannot_go_down(down) {
                        if cannot_go_left(left) && !cannot_go_top(top) {
                            *c = 'L';
                            continue;
                        }
                    }
                }

                if cannot_go_top(top) {
                    if cannot_go_down(down) && !cannot_go_left(left) && !cannot_go_right(right) {
                        *c = '-';
                        continue;
                    }
                    if cannot_go_left(left) && !cannot_go_down(down) && !cannot_go_right(right) {
                        *c = 'F';
                        continue;
                    }
                    if cannot_go_right(right) && !cannot_go_left(left) && !cannot_go_down(down) {
                        *c = '7';
                        continue;
                    }
                }

                if cannot_go_down(down) {
                    if cannot_go_left(left) && !cannot_go_top(top) && !cannot_go_right(right) {
                        *c = 'L';
                        continue;
                    }
                    if cannot_go_right(right) && !cannot_go_left(left) && !cannot_go_top(top) {
                        *c = 'J';
                        continue;
                    }
                }

                if cannot_go_left(left) {
                    if cannot_go_right(right) && !cannot_go_down(down) && !cannot_go_top(top) {
                        *c = '|';
                        continue;
                    }
                }

                v_cloned = v.clone();
            }
            map_cloned = map.clone();
        }
    }

    println!("{count}");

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

            // println!("{}, {}, {}", base, i, j);
            sum += base * (1 + i as i64 + j as i64 * 1000);
        }
    }

    println!("{sum}");
    for i in map {
        println!("{i:?}");
    }
}
