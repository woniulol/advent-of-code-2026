fn main() {
    let content = std::fs::read_to_string("data/day8-test.txt").expect("local file");
    // let content = std::fs::read_to_string("data/day8.txt").expect("local file");

    let mut input = content.lines();
    let mut next_input = || {
        return input
            .next()
            .unwrap()
            .split_once(':')
            .unwrap()
            .1
            .strip_prefix(" ")
            .unwrap();
    };

    let seed = next_input();
    let start = next_input().parse::<usize>().unwrap();
    let end = next_input().parse::<usize>().unwrap();

    println!("{}, {}, {}", seed, start, end);

    let mut password = seed.to_string();
    let mut step = 0;
    while password.len() < start + end {
        step += 1;
        let to_extend = &password.as_str()[step - 1..step + step - 1].to_string();
        for i in (0..to_extend.len()).rev() {
            password.push_str(&to_extend[i..i + 1]);
        }
    }

    println!("{step}");
    println!("{:?}", &password[start - 1..start + end - 1]);
}
