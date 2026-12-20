use std::{collections::HashMap, env, error::Error, fs};

type Point = (f64, f64);
type Instructions = HashMap<String, Vec<Instruction>>;

enum Instruction {
    At(Point),
    Offset { offset: Point, from: String },
    Between { first: String, second: String },
}

fn parse_point(input: &str) -> Result<Point, &'static str> {
    let (x, y) = input.split_once(',').ok_or("Expected x,y coordinates")?;
    let point: Point = (
        x.parse().map_err(|_| "Invalid x coordinate")?,
        y.parse().map_err(|_| "Invalid y coordinate")?,
    );
    if !point.0.is_finite() || !point.1.is_finite() {
        return Err("Coordinates must be finite");
    }
    Ok(point)
}

fn parse(input: &str) -> Result<Instructions, &'static str> {
    let mut instructions = Instructions::new();
    for line in input.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let (name, instruction) = match words.as_slice() {
            [name, "is", "at", point] => (*name, Instruction::At(parse_point(point)?)),
            [name, "is", offset, "from", from] => (
                *name,
                Instruction::Offset {
                    offset: parse_point(offset)?,
                    from: (*from).to_owned(),
                },
            ),
            [name, "is", "between", first, "and", second] => (
                *name,
                Instruction::Between {
                    first: (*first).to_owned(),
                    second: (*second).to_owned(),
                },
            ),
            _ => return Err("Invalid location instruction"),
        };
        if !name.bytes().all(|letter| letter.is_ascii_uppercase()) {
            return Err("Location names must contain only capital letters");
        }
        instructions
            .entry(name.to_owned())
            .or_default()
            .push(instruction);
    }
    Ok(instructions)
}

fn add_equation(mut row: Vec<f64>, basis: &mut [Option<Vec<f64>>]) -> Result<(), &'static str> {
    for (column, pivot) in basis.iter_mut().enumerate() {
        let factor = row[column];
        if factor.abs() < 1e-9 {
            continue;
        }
        if let Some(previous) = pivot {
            for (value, previous) in row[column..].iter_mut().zip(&previous[column..]) {
                *value -= factor * previous;
            }
        } else {
            for value in &mut row[column..] {
                *value /= factor;
            }
            *pivot = Some(row);
            return Ok(());
        }
    }

    if row[basis.len()..].iter().any(|value| value.abs() > 1e-9) {
        return Err("Conflicting location instructions");
    }
    Ok(())
}

fn evaluate(target: &str, instructions: &Instructions) -> Result<Point, &'static str> {
    let mut names: Vec<&str> = instructions.keys().map(String::as_str).collect();
    for instruction in instructions.values().flatten() {
        match instruction {
            Instruction::At(_) => {}
            Instruction::Offset { from, .. } => names.push(from),
            Instruction::Between { first, second } => names.extend([first.as_str(), second]),
        }
    }
    names.sort_unstable_by_key(|&name| (name == target, name));
    names.dedup();
    let indices: HashMap<&str, usize> = names
        .iter()
        .enumerate()
        .map(|(index, &name)| (name, index))
        .collect();
    let target = *indices.get(target).ok_or("Undefined location")?;
    let count = names.len();
    let mut basis = vec![None; count];

    for &name in &names {
        for instruction in instructions.get(name).into_iter().flatten() {
            let mut row = vec![0.0; count + 2];
            row[indices[name]] = 1.0;
            match instruction {
                Instruction::At((x, y)) => {
                    row[count] = *x;
                    row[count + 1] = *y;
                }
                Instruction::Offset { offset, from } => {
                    row[indices[from.as_str()]] -= 1.0;
                    row[count] = offset.0;
                    row[count + 1] = offset.1;
                }
                Instruction::Between { first, second } => {
                    row[indices[name]] += 1.0;
                    row[indices[first.as_str()]] -= 1.0;
                    row[indices[second.as_str()]] -= 1.0;
                }
            }
            add_equation(row, &mut basis)?;
        }
    }

    let row = basis[target]
        .as_ref()
        .ok_or("Location cannot be uniquely determined")?;
    let point = (row[count], row[count + 1]);
    if !point.0.is_finite() || !point.1.is_finite() {
        return Err("Coordinate overflow");
    }
    Ok(point)
}

fn part1(instructions: &Instructions) -> Result<Point, &'static str> {
    evaluate("SHOVEL", instructions)
}

fn part2(instructions: &Instructions) -> Result<Point, &'static str> {
    evaluate("X", instructions)
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [part, path] = args.as_slice() else {
        return Err("Usage: <day> <1|2> <input-file>".into());
    };

    let solve: fn(&Instructions) -> Result<Point, &'static str> = match part.as_str() {
        "1" => part1,
        "2" => part2,
        _ => return Err("Part must be 1 or 2".into()),
    };

    let input = fs::read_to_string(path)?;
    let instructions = parse(&input)?;
    let (x, y) = solve(&instructions)?;
    println!("{x},{y}");
    Ok(())
}
