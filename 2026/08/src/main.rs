fn main() {
    let seed = "fgncvprw".to_string();
    let pwd_start = 1529;
    let pwd_len = 16;

    let mut curr_seed = seed.clone();
    let mut step = 1;
    while curr_seed.len() < pwd_start + pwd_len {
        curr_seed.push_str(
            &curr_seed[step - 1..step - 1 + step]
                .chars()
                .rev()
                .collect::<String>(),
        );
        step += 1;
    }

    println!(
        "Part 1: {}",
        &curr_seed[pwd_start - 1..pwd_start - 1 + pwd_len]
    );

    let pwd_start = 100000000001529;
    println!(
        "Part 2: {}",
        (0..pwd_len)
            .map(|offset| char_at(&seed, pwd_start - 1 + offset as u64))
            .collect::<String>()
    );
}

fn char_at(seed: &String, mut i: u64) -> char {
    if i < seed.len() as u64 {
        return seed.chars().nth(i as usize).unwrap();
    }

    i -= seed.len() as u64;
    let step = ((8 * i + 1).isqrt() - 1) / 2;
    let offset = step * (step + 1) / 2;

    char_at(seed, 2 * step - (i - offset))
}
