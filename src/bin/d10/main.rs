use std::{collections::VecDeque, env, error::Error, fs};

type Position = (usize, usize);

struct Region {
    tiles: Vec<Vec<u8>>,
    robots: Vec<Position>,
    shelters: Vec<Position>,
}

fn parse(input: &str) -> Result<Vec<Region>, String> {
    let lines: Vec<&str> = input.lines().collect();
    let mut regions = Vec::new();

    for lines in lines
        .split(|line| line.trim().is_empty())
        .filter(|lines| !lines.is_empty())
    {
        let mut region = Region {
            tiles: Vec::new(),
            robots: Vec::new(),
            shelters: Vec::new(),
        };
        for (row, line) in lines.iter().enumerate() {
            if line.len() != lines[0].len() {
                return Err(format!(
                    "Region {}, row {}: expected {} columns, found {}",
                    regions.len() + 1,
                    row + 1,
                    lines[0].len(),
                    line.len()
                ));
            }
            for (column, tile) in line.bytes().enumerate() {
                match tile {
                    b'@' => region.robots.push((row, column)),
                    b'S' => region.shelters.push((row, column)),
                    b'#' | b'.' => (),
                    _ => return Err("Invalid region tile".into()),
                }
            }
            region.tiles.push(line.as_bytes().to_vec());
        }
        regions.push(region);
    }

    if regions.is_empty() {
        return Err("Input must contain a region".into());
    }
    Ok(regions)
}

fn shelter_distances(region: &Region, start: Position) -> Vec<Option<i64>> {
    let height = region.tiles.len();
    let width = region.tiles[0].len();
    let mut distances = vec![vec![None; width]; height];
    let mut queue = VecDeque::from([start]);
    distances[start.0][start.1] = Some(0);

    while let Some((row, column)) = queue.pop_front() {
        let distance = distances[row][column].unwrap() + 1;
        for (dr, dc) in [(-1, 0), (0, 1), (1, 0), (0, -1)] {
            let (Some(next_row), Some(next_column)) =
                (row.checked_add_signed(dr), column.checked_add_signed(dc))
            else {
                continue;
            };
            if next_row < height
                && next_column < width
                && region.tiles[next_row][next_column] != b'#'
                && distances[next_row][next_column].is_none()
            {
                distances[next_row][next_column] = Some(distance);
                queue.push_back((next_row, next_column));
            }
        }
    }

    region
        .shelters
        .iter()
        .map(|&(row, column)| distances[row][column])
        .collect()
}

fn minimum_pairing(distances: &[Vec<Option<i64>>]) -> Result<u64, &'static str> {
    let robots = distances.len();
    let shelters = distances.first().map_or(0, Vec::len);
    if robots > shelters {
        return Err("Not enough shelters for all robots");
    }

    let mut robot_potential = vec![0; robots + 1];
    let mut shelter_potential = vec![0; shelters + 1];
    let mut matched_robot = vec![0; shelters + 1];
    let mut previous_shelter = vec![0; shelters + 1];

    for robot in 1..=robots {
        matched_robot[0] = robot;
        let mut current = 0;
        let mut best_cost = vec![i64::MAX; shelters + 1];
        let mut visited = vec![false; shelters + 1];

        loop {
            visited[current] = true;
            let robot = matched_robot[current];
            let mut delta = i64::MAX;
            let mut next = 0;

            for shelter in 1..=shelters {
                if visited[shelter] {
                    continue;
                }
                if let Some(distance) = distances[robot - 1][shelter - 1] {
                    let cost = distance - robot_potential[robot] - shelter_potential[shelter];
                    if cost < best_cost[shelter] {
                        best_cost[shelter] = cost;
                        previous_shelter[shelter] = current;
                    }
                }
                if best_cost[shelter] < delta {
                    delta = best_cost[shelter];
                    next = shelter;
                }
            }

            if delta == i64::MAX {
                return Err("Robots cannot reach distinct shelters");
            }
            for shelter in 0..=shelters {
                if visited[shelter] {
                    robot_potential[matched_robot[shelter]] += delta;
                    shelter_potential[shelter] -= delta;
                } else if best_cost[shelter] != i64::MAX {
                    best_cost[shelter] -= delta;
                }
            }
            current = next;
            if matched_robot[current] == 0 {
                break;
            }
        }

        loop {
            let previous = previous_shelter[current];
            matched_robot[current] = matched_robot[previous];
            current = previous;
            if current == 0 {
                break;
            }
        }
    }

    Ok((-shelter_potential[0]) as u64)
}

fn part1(regions: &[Region]) -> Result<u64, String> {
    regions
        .iter()
        .enumerate()
        .try_fold(1u64, |product, (index, region)| {
            let distances: Vec<_> = region
                .robots
                .iter()
                .map(|&robot| shelter_distances(region, robot))
                .collect();
            let instructions = minimum_pairing(&distances)
                .map_err(|error| format!("Region {}: {error}", index + 1))?;
            product
                .checked_mul(instructions)
                .ok_or_else(|| "Region product exceeds u64".into())
        })
}

fn part2(_regions: &[Region]) -> Result<u64, String> {
    todo!("Solve part 2")
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [part, path] = args.as_slice() else {
        return Err("Usage: <day> <1|2> <input-file>".into());
    };

    let solve: fn(&[Region]) -> Result<u64, String> = match part.as_str() {
        "1" => part1,
        "2" => part2,
        _ => return Err("Part must be 1 or 2".into()),
    };

    let input = fs::read_to_string(path)?;
    println!("{}", solve(&parse(&input)?)?);
    Ok(())
}
