use std::{env, error::Error, fs};

fn parse(input: &str) -> &str {
    input
}

fn part1(_input: &str) -> u64 {
    todo!("Solve part 1")
}

fn part2(_input: &str) -> u64 {
    todo!("Solve part 2")
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [part, path] = args.as_slice() else {
        return Err("Usage: <day> <1|2> <input-file>".into());
    };

    let solve: fn(&str) -> u64 = match part.as_str() {
        "1" => part1,
        "2" => part2,
        _ => return Err("Part must be 1 or 2".into()),
    };

    let input = fs::read_to_string(path)?;
    println!("{}", solve(parse(&input)));
    Ok(())
}
