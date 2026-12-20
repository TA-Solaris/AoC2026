use std::{env, error::Error, fs};

fn parse(input: &str) -> Result<Vec<&[u8]>, &'static str> {
    let barcodes: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    if barcodes.iter().any(|barcode| {
        barcode.is_empty() || barcode.iter().any(|colour| !b"roygbv?".contains(colour))
    }) {
        return Err("Barcodes must be non-empty and contain only r, o, y, g, b, v, or ?");
    }
    Ok(barcodes)
}

fn minimum_instructions(barcode: &[u8]) -> u64 {
    for length in 1..barcode.len() {
        let mut instructions = vec![b'?'; length];
        let mut valid = true;
        for (position, &colour) in barcode.iter().enumerate() {
            if colour == b'?' {
                continue;
            }
            let slot = position % length;
            if instructions[slot] != b'?' && instructions[slot] != colour {
                valid = false;
                break;
            }
            instructions[slot] = colour;
        }
        if valid {
            return length as u64;
        }
    }
    barcode.len() as u64
}

fn part1(barcodes: &[&[u8]]) -> u64 {
    barcodes
        .iter()
        .map(|barcode| minimum_instructions(barcode))
        .sum()
}

fn part2(barcodes: &[&[u8]]) -> u64 {
    minimum_instructions(&barcodes.concat())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [part, path] = args.as_slice() else {
        return Err("Usage: <day> <1|2> <input-file>".into());
    };

    let solve: fn(&[&[u8]]) -> u64 = match part.as_str() {
        "1" => part1,
        "2" => part2,
        _ => return Err("Part must be 1 or 2".into()),
    };

    let input = fs::read_to_string(path)?;
    let barcodes = parse(&input)?;
    println!("{}", solve(&barcodes));
    Ok(())
}
