fn main() {
    let input = aoc_base::read_input_grid_bool('#');
    let mut result_p1 = 0;
    let mut result_p2 = 0;

    for r in 0..input.len() {
        for c in 0..input[r].len() {
            for size in 1..input.len() {
                if c + size >= input.len() || r + size >= input.len() {
                    continue;
                }

                if input[r][c]
                    && input[r + size][c]
                    && input[r][c + size]
                    && input[r + size][c + size]
                {
                    result_p1 += 1;
                    result_p2 += 1;
                }

                for size2 in 1..input.len() {
                    if r + size2 < input.len()
                        && r + size2 + size < input.len()
                        && r + size + size2 < input.len()
                        && (c as isize - size2 as isize) >= 0
                        && (c as isize + size as isize - size2 as isize) >= 0
                    {
                        if input[r][c]
                            && input[r + size][c - size2]
                            && input[r + size2][c + size]
                            && input[r + size2 + size][c + size - size2]
                        {
                            result_p2 += 1;
                        }
                    }
                }
            }
        }
    }

    println!("Part 1: {}", result_p1);
    println!("Part 2: {}", result_p2);
}
