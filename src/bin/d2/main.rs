use std::{env, error::Error, fs};

fn parse(input: &str) -> Result<Vec<u64>, &'static str> {
    input
        .trim()
        .bytes()
        .map(|colour| match colour {
            b'r' => Ok(0),
            b'o' => Ok(1),
            b'y' => Ok(2),
            b'g' => Ok(3),
            b'b' => Ok(4),
            b'v' => Ok(5),
            _ => Err("Invalid waypoint colour"),
        })
        .collect()
}

fn distance(current: u64, next: u64) -> u64 {
    (next + 5 - current) % 6 + 1
}

fn total_distance(input: &[u64]) -> u64 {
    let mut current = 0;
    let mut total = 0;
    for &next in input {
        total += distance(current, next);
        current = next;
    }
    total
}

fn part1(input: &[u64]) -> u64 {
    total_distance(input)
}

fn part2(input: &[u64]) -> u64 {
    let mut waypoints = input.to_vec();
    waypoints.sort_unstable_by_key(|&colour| (6 - colour) % 6);
    total_distance(&waypoints)
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [part, path] = args.as_slice() else {
        return Err("Usage: <day> <1|2> <input-file>".into());
    };

    let solve: fn(&[u64]) -> u64 = match part.as_str() {
        "1" => part1,
        "2" => part2,
        _ => return Err("Part must be 1 or 2".into()),
    };

    let input = fs::read_to_string(path)?;
    let waypoints = parse(&input)?;
    println!("{}", solve(&waypoints));
    Ok(())
}
