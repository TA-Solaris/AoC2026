use std::{collections::HashMap, env, error::Error, fs, num::ParseIntError};

fn parse(input: &str) -> Result<Vec<u64>, ParseIntError> {
    input.lines().map(str::parse).collect()
}

fn part1(input: &[u64]) -> u64 {
    let mut counts = HashMap::new();
    for &number in input {
        *counts.entry(number).or_insert(0_usize) += 1;
    }

    let mut top_three = [(0, 0); 3];
    for (number, count) in counts {
        if count > top_three[0].1 {
            top_three[0] = (number, count);
            top_three.sort_unstable_by_key(|&(_, count)| count);
        }
    }

    top_three.into_iter().map(|(number, _)| number).product()
}

fn part2(_input: &[u64]) -> u64 {
    todo!("Solve part 2")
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
    let numbers = parse(&input)?;
    println!("{}", solve(&numbers));
    Ok(())
}
