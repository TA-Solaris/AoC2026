use std::{env, error::Error, fs};

struct Input {
    seed: Vec<u8>,
    start: u64,
    length: u64,
}

fn parse(input: &str) -> Result<Input, &'static str> {
    let lines: Vec<&str> = input.lines().collect();
    let [seed, start, length] = lines.as_slice() else {
        return Err("Expected seed, password start, and password length");
    };
    let seed = seed.strip_prefix("Seed:").ok_or("Missing seed")?.trim();
    if seed.is_empty() || !seed.bytes().all(|letter| letter.is_ascii_alphabetic()) {
        return Err("Seed must contain ASCII letters");
    }
    let start: u64 = start
        .strip_prefix("Password start:")
        .ok_or("Missing password start")?
        .trim()
        .parse()
        .map_err(|_| "Invalid password start")?;
    let length: u64 = length
        .strip_prefix("Password length:")
        .ok_or("Missing password length")?
        .trim()
        .parse()
        .map_err(|_| "Invalid password length")?;
    if start == 0 || length == 0 {
        return Err("Password start and length must be positive");
    }
    Ok(Input {
        seed: seed.as_bytes().to_vec(),
        start,
        length,
    })
}

fn resolve_seed_letter(seed: &[u8], position: u64) -> char {
    if position <= seed.len() as u64 {
        return char::from(seed[position as usize - 1]);
    }
    let position = u128::from(position);
    let distance = position - seed.len() as u128;
    let step = (8 * distance - 1).isqrt().div_ceil(2);
    let previous_length = seed.len() as u128 + step * (step - 1) / 2;
    let source = previous_length + 2 * step - position;
    resolve_seed_letter(seed, source as u64)
}

fn resolve_password(input: &Input, start: u64) -> Result<String, &'static str> {
    let end = start
        .checked_add(input.length - 1)
        .ok_or("Password position overflow")?;
    if input.seed.len() == 1 && end > 2 {
        return Err("Seed is too short to extend this far");
    }
    Ok((start..=end)
        .map(|position| resolve_seed_letter(&input.seed, position))
        .collect())
}

fn part1(input: &Input) -> Result<String, &'static str> {
    resolve_password(input, input.start)
}

fn part2(input: &Input) -> Result<String, &'static str> {
    let start = input
        .start
        .checked_add(100_000_000_000_000)
        .ok_or("Password position overflow")?;
    resolve_password(input, start)
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [part, path] = args.as_slice() else {
        return Err("Usage: <day> <1|2> <input-file>".into());
    };

    let solve: fn(&Input) -> Result<String, &'static str> = match part.as_str() {
        "1" => part1,
        "2" => part2,
        _ => return Err("Part must be 1 or 2".into()),
    };

    let input = fs::read_to_string(path)?;
    println!("{}", solve(&parse(&input)?)?);
    Ok(())
}
