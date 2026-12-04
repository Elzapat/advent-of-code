fn main() {
    let input = aoc_base::read_input();
    let mut result_p1 = 0;

    for line in input.lines() {
        if line.chars().all(|c| c == '?') {
            result_p1 += 1;
            continue;
        }

        let n_unknown = line.chars().filter(|c| *c == '?').count() as u32;

        if n_unknown as usize == line.len() - 1 {
            result_p1 += 1;
            continue;
        }

        if n_unknown == 0 {
            result_p1 += print(line.to_string());
            continue;
        }

        let mut min_instr = usize::MAX;

        for i in 0..10_u32.pow(n_unknown as u32) {
            let mut barcode = line.to_string();
            let state = format!("{:0width$}", i, width = n_unknown as usize);

            for n in state.to_string().chars() {
                let index = barcode.chars().position(|c| c == '?').unwrap();

                barcode.replace_range(
                    index..index + 1,
                    match n {
                        '0' => "r",
                        '1' => "o",
                        '2' => "y",
                        '3' => "g",
                        '4' => "b",
                        _ => "v",
                    },
                );
            }

            min_instr = min_instr.min(print(barcode));
        }

        result_p1 += min_instr;
    }

    println!("Part 1: {}", result_p1);

    let barcode = input.replace("\n", "");
    let mut unknown_positions = vec![];

    for (i, c) in barcode.chars().enumerate() {
        if c == '?' {
            unknown_positions.push(i);
        }
    }

    'main: for size in 1..barcode.len() {
        let mut section = barcode[0..size].to_string();

        for i in (size..barcode.len()).step_by(size) {
            for j in 0..section.len() {
                if i + j >= barcode.len() {
                    break;
                }

                if &barcode[i + j..i + j + 1] == "?" {
                    continue;
                }

                if &section[j..j + 1] == "?" {
                    section.replace_range(j..j + 1, &barcode[i + j..i + j + 1]);
                } else if &section[j..j + 1] != &barcode[i + j..i + j + 1] {
                    continue 'main;
                }
            }
        }

        println!("Part 2: {}", section.len());
        break 'main;
    }
}

fn print(barcode: String) -> usize {
    let mut min_instructions = usize::MAX;

    for i in 1..=barcode.len() {
        let repeats = barcode.len() / i;
        let rem = barcode.len() % i;
        let pattern = &barcode[0..i];
        let mut pattern_works = true;

        if rem > 0 && &barcode[barcode.len() - rem..barcode.len()] != &pattern[0..rem] {
            continue;
        }

        for j in 0..repeats {
            if &barcode[i * j..i * j + i] != pattern {
                pattern_works = false;
                break;
            }
        }

        if pattern_works {
            min_instructions = min_instructions.min(pattern.len());
        }
    }

    min_instructions
}
