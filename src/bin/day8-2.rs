// const SEED: &str = "abcde";
// const START: usize = 60;
// const ADD: usize = 100000000000000;
// const LEN: usize = 8;

const SEED: &str = "rhkgtncq";
const START: usize = 1320;
const ADD: usize = 100000000000000;
const LEN: usize = 16;

// const SEED: &str = "abcde";
// const START: usize = 60;
// const ADD: usize = 0;
// const LEN: usize = 8;

fn steps_for_len(len: usize) -> usize {
    if len <= SEED.len() {
        return 0;
    }
    for i in 1..u64::MAX {
        if i * (i + 1) / 2 >= (len - SEED.len()) as u64 {
            return i as usize;
        }
    }
    panic!("unable to solve step number");
}

fn len_after_steps(n: usize) -> usize {
    return (n + 1) * n / 2 + SEED.len();
}

fn main() {
    let steps = steps_for_len(START + ADD + LEN);
    let len_for_prev_step = len_after_steps(steps - 1);
    println!("{}", steps);
    println!("{}", len_for_prev_step);

    let mut password = SEED.to_string();
    let mut step = 0;
    while password.len() < steps * 2 {
        step += 1;
        let to_extend = &password.as_str()[step - 1..step + step - 1].to_string();
        for i in (0..to_extend.len()).rev() {
            password.push_str(&to_extend[i..i + 1]);
        }
    }
    // println!("{}", password);
    println!("{}", step);
    println!("{}", password.len());
    // println!("{:?}", &password[START - 1..START + LEN - 1]);
    //
    let password = password[0..steps * 2].to_string();
    // println!("{}", password);

    let offset = ADD + START - len_for_prev_step;
    let mut i = 0;
    for c in password.chars().rev() {
        i += 1;
        if i <= offset {
            continue;
        }
        if i > offset + LEN {
            break;
        }
        println!("{c}");
    }
}
