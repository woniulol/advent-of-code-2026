fn get_position(s: u8) -> u32 {
    return match s {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!("unknow str"),
    };
}

fn main() {
    let mut distance: u32 = 0;
    let mut prev_position: u32 = 0;
    let mut steps = std::fs::read("data/day2.txt").unwrap();
    steps.pop();

    for step in steps {
        let new_position = get_position(step.clone());

        if new_position > prev_position {
            distance += new_position - prev_position;
        } else {
            distance += (5 - prev_position) + new_position + 1;
        }

        prev_position = new_position;
    }

    println!("{distance}");
}
