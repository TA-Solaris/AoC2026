use std::{
    collections::{HashMap, HashSet},
    env,
    error::Error,
    fs,
};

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

fn evaluate(
    name: &str,
    instructions: &Instructions,
    cache: &mut HashMap<String, Point>,
    visiting: &mut HashSet<String>,
) -> Result<Point, &'static str> {
    if let Some(&point) = cache.get(name) {
        return Ok(point);
    }
    let definitions = instructions.get(name).ok_or("Undefined location")?;
    let [instruction] = definitions.as_slice() else {
        return Err("Duplicate location name");
    };
    if !visiting.insert(name.to_owned()) {
        return Err("Cyclic location dependency");
    }

    let point = match instruction {
        Instruction::At(point) => *point,
        Instruction::Offset { offset, from } => {
            let (x, y) = evaluate(from, instructions, cache, visiting)?;
            (x + offset.0, y + offset.1)
        }
        Instruction::Between { first, second } => {
            let (x1, y1) = evaluate(first, instructions, cache, visiting)?;
            let (x2, y2) = evaluate(second, instructions, cache, visiting)?;
            (x1.midpoint(x2), y1.midpoint(y2))
        }
    };
    if !point.0.is_finite() || !point.1.is_finite() {
        return Err("Coordinate overflow");
    }
    visiting.remove(name);
    cache.insert(name.to_owned(), point);
    Ok(point)
}

fn part1(instructions: &Instructions) -> Result<Point, &'static str> {
    evaluate(
        "SHOVEL",
        instructions,
        &mut HashMap::new(),
        &mut HashSet::new(),
    )
}

fn part2(_instructions: &Instructions) -> Result<Point, &'static str> {
    todo!("Solve part 2")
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
