use std::collections::HashMap;

fn main() {
    let input = aoc_base::read_input();

    let mut occ: HashMap<i32, i32> = HashMap::new();

    for line in input.lines() {
        let n = line.parse::<i32>().unwrap();

        if occ.contains_key(&n) {
            let n_mut = occ.get_mut(&n).unwrap();
            *n_mut += 1;
        } else {
            occ.insert(n, 1);
        }
    }

    let mut values = occ.values().collect::<Vec<&i32>>();
    values.sort();
    values.reverse();

    let mut result = 1;

    for (k, v) in &occ {
        if v == values[0] || v == values[1] || v == values[2] {
            result *= k;
        }
    }

    println!("Part 1: {}", result);

    let mut result_p2 = 1;

    for (k, v) in &occ {
        if v == values[values.len() - 1]
            || v == values[values.len() - 2]
            || v == values[values.len() - 3]
        {
            result_p2 *= k;
        }
    }

    println!("Part 2: {}", result_p2);
}
