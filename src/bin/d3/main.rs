use std::{env, error::Error, fs};

fn parse(input: &str) -> Result<Vec<&[u8]>, &'static str> {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    if grid.is_empty() || grid[0].is_empty() {
        return Err("Map must not be empty");
    }
    if grid.iter().any(|row| {
        row.len() != grid[0].len() || row.iter().any(|&cell| cell != b'.' && cell != b'#')
    }) {
        return Err("Map must be rectangular and contain only . or #");
    }
    Ok(grid)
}

fn part1(grid: &[&[u8]]) -> u64 {
    let mut count = 0;
    for (y, row) in grid.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if cell != b'#' {
                continue;
            }
            for side in 1..(grid.len() - y).min(row.len() - x) {
                if row[x + side] == b'#'
                    && grid[y + side][x] == b'#'
                    && grid[y + side][x + side] == b'#'
                {
                    count += 1;
                }
            }
        }
    }
    count
}

fn part2(grid: &[&[u8]]) -> u64 {
    let mut count = part1(grid);
    for (y, row) in grid.iter().enumerate() {
        for (x, &cell) in row.iter().enumerate() {
            if cell != b'#' {
                continue;
            }
            for dx in 1..(grid.len() - y).min(row.len() - x) {
                let max_dy = x.min(grid.len() - y - dx - 1);
                for dy in 1..=max_dy {
                    if grid[y + dy][x + dx] == b'#'
                        && grid[y + dx][x - dy] == b'#'
                        && grid[y + dx + dy][x + dx - dy] == b'#'
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    count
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
    let grid = parse(&input)?;
    println!("{}", solve(&grid));
    Ok(())
}
