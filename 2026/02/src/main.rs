fn main() {
    let input = aoc_base::read_input();

    let mut result_p1 = 0;
    let mut result_p2 = 0;

    let path = input.lines().next().unwrap().chars().collect::<Vec<char>>();
    let waypoints = "roygbv".to_string();
    let mut pos = 0;

    for c in &path {
        pos = (pos + 1) % waypoints.len();
        result_p1 += 1;
        while &waypoints.chars().nth(pos).unwrap() != c {
            pos = (pos + 1) % waypoints.len();
            result_p1 += 1;
        }
    }

    let mut path_num = path
        .iter()
        .map(|c| match c {
            'r' => 1,
            'o' => 6,
            'y' => 5,
            'g' => 4,
            'b' => 3,
            'v' => 2,
            _ => unreachable!(),
        })
        .collect::<Vec<i32>>();
    path_num.sort();
    let path_c = path_num
        .iter()
        .map(|c| match c {
            1 => 'r',
            6 => 'o',
            5 => 'y',
            4 => 'g',
            3 => 'b',
            2 => 'v',
            _ => unreachable!(),
        })
        .collect::<Vec<char>>();

    let mut pos = 0;

    for c in &path_c {
        pos = (pos + 1) % waypoints.len();
        result_p2 += 1;
        while &waypoints.chars().nth(pos).unwrap() != c {
            pos = (pos + 1) % waypoints.len();
            result_p2 += 1;
        }
    }

    println!("Part 1: {}", result_p1);
    println!("Part 2: {}", result_p2);
}
