use aoc_base::Point;
use pathfinding::directed::dijkstra::dijkstra;

fn main() {
    let input = aoc_base::read_input();
    let mut mazes = vec![];
    let mut result_p1 = 1_u64;
    let mut result_p2 = 1_u64;

    let mut curr_grid = vec![];
    for line in input.lines() {
        if line.is_empty() {
            mazes.push(curr_grid.clone());
            curr_grid.drain(..);
            continue;
        }

        curr_grid.push(line.chars().map(|c| c as u8).collect::<Vec<u8>>());
    }

    mazes.push(curr_grid.clone());
    curr_grid.drain(..);

    for maze in &mazes {
        let mut total_instructions_p1 = 0;
        let mut starts = vec![];
        let mut ends = vec![];

        for r in 0..maze.len() {
            for c in 0..maze[r].len() {
                if maze[r][c] == b'@' {
                    starts.push(Point::new(r, c));
                } else if maze[r][c] == b'S' {
                    ends.push(Point::new(r, c));
                }
            }
        }

        for start in &starts {
            let path = dijkstra(
                start,
                |p| {
                    p.get_4_neighbours(maze.len(), maze[0].len())
                        .iter()
                        .filter(|p| maze[p.r][p.c] != b'#')
                        .map(|p| (*p, 1))
                        .collect::<Vec<(Point, usize)>>()
                },
                |p| ends.contains(p),
            )
            .unwrap();

            total_instructions_p1 += path.0.len() as u64 - 1;
        }

        let path = dijkstra(
            &starts,
            |robots| {
                // dbg!(&robots);
                // dbg!(
                //     robots
                //         .iter()
                //         .map(|r| get_4_neighbours_walls(*r, maze))
                //         .collect::<Vec<Vec<Point>>>()
                // );
                let neighbours = robots
                    .iter()
                    .map(|r| get_4_neighbours_walls(*r, maze))
                    .collect::<Vec<Vec<Point>>>();

                let mut robots_neighbours = vec![vec![]; neighbours[0].len()];

                for i in 0..neighbours[0].len() {
                    for j in 0..neighbours.len() {
                        robots_neighbours[i].push(neighbours[j][i]);
                    }
                }
                // dbg!(&robots_neighbours);

                robots_neighbours
                    .into_iter()
                    .map(|r| (r, 1))
                    .collect::<Vec<(Vec<Point>, usize)>>()
            },
            |r| r.iter().all(|r| ends.contains(r)),
        )
        .unwrap();

        println!("{}", path.0.len() - 1);

        result_p1 *= total_instructions_p1;
        result_p2 *= path.0.len() as u64 - 1;
    }

    println!("Part 1: {result_p1}");
    // 11424
    println!("Part 2: {result_p2}");
}

fn get_4_neighbours_walls(point: Point, maze: &Vec<Vec<u8>>) -> Vec<Point> {
    point
        .get_4_neighbours(maze.len(), maze[0].len())
        .into_iter()
        .map(|p| if maze[p.r][p.c] == b'#' { point } else { p })
        .collect()
}
