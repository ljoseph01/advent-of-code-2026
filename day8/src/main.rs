fn extend_password(seed: String, required_length: usize) -> String {
    let mut out = String::with_capacity(required_length);
    out.push_str(&seed);
    let mut n = 1;
    while out.len() < required_length {
        let tail: String = out
            .chars()
            .skip(n - 1)
            .take(n)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        out.push_str(&tail);
        println!("{n}, {out}, {tail}");
        n += 1;
    }
    out
}

fn get_index_in_seed(index: usize, seed_len: usize) -> usize {
    if index < seed_len {
        return index;
    }

    // How far ahead of the seed we are
    let offset = index - seed_len;

    // Special case. 0 choose 2 is technically 1 but maths doesn't work nicely with usize.
    // Just shortcutting
    if offset == 0 {
        return 0;
    }
    // This char was added in the nth group
    let n = {
        if offset == 0 { return 0; };
        let offset = offset as f64;
        // quadratic equation is (1 +- sqrt(1 + 8*offset)) / (2)
        let candidate1 = (1.0 + (1.0 + 8.0 * offset).sqrt()) / 2.0;
        let candidate2 = (1.0 - (1.0 + 8.0 * offset).sqrt()) / 2.0;
        if candidate1 > 0.0 {
            candidate1
        }
        else if candidate2 > 0.0 {
            candidate2
        }
        else {
            panic!("Neither candidate is positive")
        }
    }.floor() as usize;
    // Offset after seed of the first char in the nth group
    let n_choose_2 = n * (n - 1) / 2;
    let index_within_nth_group = offset - n_choose_2;
    let reverse_of_index_within_group = n - index_within_nth_group - 1;
    let result = n - 1 + reverse_of_index_within_group;

    // println!(
    //     "Index = {index} | Offset = {offset} | N = {n} | NC2 = {n_choose_2} | index in N = {index_within_nth_group} | rev = {reverse_of_index_within_group} | maps = {result}"
    // );

    get_index_in_seed(result, seed_len)
}

fn gen_password(seed: String, start_pos: usize, len: usize) -> String {
    let extended = extend_password(seed, start_pos + len);
    extended[start_pos - 1..start_pos + len - 1].into()
}

fn gen_password_but_efficient(seed: String, start_pos: usize, len: usize) -> String {
    let mut out = String::with_capacity(len);
    let seed_len = seed.len();
    for index in start_pos..start_pos + len {
        let index_in_seed = get_index_in_seed(index - 1, seed_len);
        out.push(seed.chars().nth(index_in_seed).unwrap());
    }
    out
}

fn main() {
    let example_pass = gen_password("abcde".into(), 60, 8);
    println!("The example password is {example_pass}");
    let example_pass = gen_password_but_efficient("abcde".into(), 60, 8);
    println!("The example password with the new algo is {example_pass}");
    let real_pass = gen_password("ndsmjrhf".into(), 1489, 16);
    println!("The real password is {real_pass}");

    const TO_ADD: usize = 100000000000000;
    let example_pass = gen_password_but_efficient("abcde".into(), 60 + TO_ADD, 8);
    println!("The example password with the addition is {example_pass}");
    let real_pass = gen_password_but_efficient("ndsmjrhf".into(), 1489 + TO_ADD, 16);
    println!("The real password is {real_pass}");

    // for i in 0..50 {
    //     println!("index {i} maps to {}", get_index_in_seed(i, 5));
    // }
}
