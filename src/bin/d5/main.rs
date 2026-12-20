use std::{collections::HashSet, env, error::Error, fs};

#[derive(Clone)]
enum Instruction {
    Append(String),
    Multiply(u64),
    Divide(u64),
    Replace { from: String, to: String },
    Octal,
    Backspace,
}

fn parse(input: &str) -> Result<Vec<Instruction>, &'static str> {
    input
        .split_whitespace()
        .map(|button| {
            let button = button
                .strip_prefix('[')
                .and_then(|button| button.strip_suffix(']'))
                .ok_or("Buttons must be enclosed in brackets")?;

            if button == "oct" {
                Ok(Instruction::Octal)
            } else if button == "bksp" {
                Ok(Instruction::Backspace)
            } else if let Some(number) = button.strip_prefix('*') {
                Ok(Instruction::Multiply(
                    number.parse().map_err(|_| "Invalid multiplier")?,
                ))
            } else if let Some(number) = button.strip_prefix('/') {
                let divisor = number.parse().map_err(|_| "Invalid divisor")?;
                if divisor == 0 {
                    return Err("Cannot divide by zero");
                }
                Ok(Instruction::Divide(divisor))
            } else if let Some((from, to)) = button.split_once("->") {
                if [from, to].iter().any(|digits| {
                    digits.is_empty() || !digits.bytes().all(|digit| digit.is_ascii_digit())
                }) {
                    return Err("Replacement values must contain digits");
                }
                Ok(Instruction::Replace {
                    from: from.to_owned(),
                    to: to.to_owned(),
                })
            } else if !button.is_empty() && button.bytes().all(|digit| digit.is_ascii_digit()) {
                Ok(Instruction::Append(button.to_owned()))
            } else {
                Err("Invalid button")
            }
        })
        .collect()
}

fn execute_instruction(
    value: u64,
    instruction: &Instruction,
    max_value: Option<u64>,
) -> Result<u64, &'static str> {
    let next = match instruction {
        Instruction::Append(digits) => format!("{value}{digits}").parse().ok(),
        Instruction::Multiply(factor) => value.checked_mul(*factor),
        Instruction::Divide(divisor) => Some(value / divisor),
        Instruction::Replace { from, to } => value.to_string().replace(from, to).parse().ok(),
        Instruction::Octal => format!("{value:o}").parse().ok(),
        Instruction::Backspace => Some(value / 10),
    };
    match max_value {
        Some(max_value) => Ok(next.filter(|&next| next <= max_value).unwrap_or(value)),
        None => next.ok_or("Displayed value exceeds u64"),
    }
}

fn execute_instructions(
    instructions: &[Instruction],
    max_value: Option<u64>,
) -> Result<u64, &'static str> {
    instructions.iter().try_fold(0, |value, instruction| {
        execute_instruction(value, instruction, max_value)
    })
}

fn generate_permutations(
    instructions: &[Instruction],
    limit: usize,
) -> Result<Vec<Vec<Instruction>>, &'static str> {
    let mut seen = HashSet::from([0]);
    let mut permutations = vec![Vec::new()];
    let mut index = 0;

    while index < permutations.len() && permutations[index].len() < limit {
        let value = execute_instructions(&permutations[index], None)?;
        for instruction in instructions {
            let next = execute_instruction(value, instruction, None)?;
            if seen.insert(next) {
                let mut sequence = permutations[index].clone();
                sequence.push(instruction.clone());
                permutations.push(sequence);
            }
        }
        index += 1;
    }

    Ok(permutations)
}

fn part1(instructions: &[Instruction]) -> Result<u64, &'static str> {
    let limit = 3;
    generate_permutations(instructions, limit)?
        .iter()
        .try_fold(0_u64, |sum, sequence| {
            sum.checked_add(execute_instructions(sequence, None)?)
                .ok_or("Sum exceeds u64")
        })
}

fn part2(instructions: &[Instruction]) -> Result<u64, &'static str> {
    let mut seen = HashSet::from([0]);
    let mut values = vec![0];
    let mut index = 0;

    while index < values.len() {
        for instruction in instructions {
            let next = execute_instruction(values[index], instruction, Some(9999))?;
            if seen.insert(next) {
                values.push(next);
            }
        }
        index += 1;
    }

    Ok(values.into_iter().sum())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [part, path] = args.as_slice() else {
        return Err("Usage: <day> <1|2> <input-file>".into());
    };

    let solve: fn(&[Instruction]) -> Result<u64, &'static str> = match part.as_str() {
        "1" => part1,
        "2" => part2,
        _ => return Err("Part must be 1 or 2".into()),
    };

    let input = fs::read_to_string(path)?;
    let instructions = parse(&input)?;
    println!("{}", solve(&instructions)?);
    Ok(())
}
