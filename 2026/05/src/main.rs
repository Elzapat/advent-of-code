use std::collections::HashSet;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum Instruction {
    Add(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Bksp,
    None,
}

fn main() {
    let instructions = vec![
        Instruction::Add(5),
        Instruction::Multiply(7),
        Instruction::Multiply(6),
        Instruction::Replace(1, 9),
        Instruction::Octal,
        Instruction::Bksp,
        Instruction::Add(9),
        Instruction::Divide(2),
        Instruction::Replace(0, 8),
        Instruction::None,
    ];
    let _instructions_ex = vec![
        Instruction::Add(9),
        Instruction::Multiply(9),
        Instruction::Divide(2),
        Instruction::Replace(1, 9),
        Instruction::Octal,
        Instruction::Bksp,
        Instruction::None,
    ];
    let mut reachable = HashSet::new();

    for &instr1 in &instructions {
        for &instr2 in &instructions {
            for &instr3 in &instructions {
                let mut screen = 0;

                screen = apply_instr(screen, instr1);
                screen = apply_instr(screen, instr2);
                screen = apply_instr(screen, instr3);

                reachable.insert(screen);
            }
        }
    }

    let mut part2_results = HashSet::new();
    part2(
        &instructions
            .into_iter()
            .filter(|&i| i != Instruction::None)
            .collect(),
        0,
        &mut part2_results,
        0,
    );

    println!("Part 1: {}", reachable.iter().sum::<u64>());
    println!("Part 2: {}", part2_results.iter().sum::<u64>());
}

#[memoize::memoize(Ignore: possible_results, Ignore: instructions)]
fn part2(
    instructions: &Vec<Instruction>,
    screen: u64,
    possible_results: &mut HashSet<u64>,
    depth: u32,
) {
    if screen > 9999 || depth > 50 {
        return;
    }

    possible_results.insert(screen);

    for &instr in instructions {
        let new_screen = apply_instr(screen, instr);
        if new_screen != screen {
            part2(instructions, new_screen, possible_results, depth + 1);
        }
    }
}

fn apply_instr(screen: u64, instr: Instruction) -> u64 {
    match instr {
        Instruction::Add(n) => format!("{screen}{n}").parse::<u64>().unwrap(),
        Instruction::Multiply(n) => screen * n,
        Instruction::Divide(n) => screen / n,
        Instruction::Replace(n, m) => screen
            .to_string()
            .replace(&n.to_string(), &m.to_string())
            .parse::<u64>()
            .unwrap(),
        Instruction::Octal => format!("{screen:o}").parse::<u64>().unwrap(),
        Instruction::Bksp => screen / 10,
        Instruction::None => screen,
    }
}
