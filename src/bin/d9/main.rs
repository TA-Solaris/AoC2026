use std::{collections::VecDeque, env, error::Error, fs};

type Board = Vec<Vec<u8>>;
type Options = Vec<Vec<u8>>;

const NORTH: u8 = 1;
const EAST: u8 = 2;
const SOUTH: u8 = 4;
const WEST: u8 = 8;

const TILES: [(u8, u8, u64); 7] = [
    (b'#', 0, 0),
    (b'|', NORTH | SOUTH, 2),
    (b'-', EAST | WEST, 3),
    (b'F', SOUTH | EAST, 5),
    (b'7', SOUTH | WEST, 7),
    (b'L', NORTH | EAST, 11),
    (b'J', NORTH | WEST, 13),
];

fn parse(input: &str) -> Result<Board, &'static str> {
    let board: Board = input.lines().map(|line| line.as_bytes().to_vec()).collect();
    if board.is_empty() || board[0].is_empty() {
        return Err("Board must not be empty");
    }
    if board.iter().any(|row| row.len() != board[0].len()) {
        return Err("Board must be rectangular");
    }
    if board
        .iter()
        .flatten()
        .any(|&tile| tile != b'.' && !TILES.iter().any(|&(symbol, _, _)| tile == symbol))
    {
        return Err("Invalid board tile");
    }
    Ok(board)
}

fn trace_options(board: &Board) -> Options {
    board
        .iter()
        .map(|row| {
            row.iter()
                .map(|&tile| {
                    TILES
                        .iter()
                        .enumerate()
                        .filter(|&(_, &(symbol, _, _))| {
                            tile == symbol || tile == b'.' && symbol != b'#'
                        })
                        .fold(0, |options, (index, _)| options | (1 << index))
                })
                .collect()
        })
        .collect()
}

fn neighbours(
    row: usize,
    column: usize,
    height: usize,
    width: usize,
) -> [Option<(usize, usize)>; 4] {
    [(-1, 0), (0, 1), (1, 0), (0, -1)].map(|(dr, dc)| {
        row.checked_add_signed(dr)
            .zip(column.checked_add_signed(dc))
            .filter(|&(r, c)| r < height && c < width)
    })
}

fn propagate(options: &mut Options) -> Result<(), &'static str> {
    let height = options.len();
    let width = options[0].len();
    let connecting = [NORTH, EAST, SOUTH, WEST].map(|direction| {
        TILES
            .iter()
            .enumerate()
            .filter(|&(_, &(_, connections, _))| connections & direction != 0)
            .fold(0u8, |options, (index, _)| options | (1 << index))
    });
    let mut queue: VecDeque<(usize, usize)> = (0..height)
        .flat_map(|row| (0..width).map(move |column| (row, column)))
        .collect();

    while let Some((row, column)) = queue.pop_front() {
        let neighbours = neighbours(row, column, height, width);
        let mut remaining = options[row][column];
        for (direction, neighbour) in neighbours.iter().enumerate() {
            let adjacent = neighbour.map_or(1, |(r, c)| options[r][c]);
            let incoming = connecting[(direction + 2) % 4];
            if adjacent & incoming == 0 {
                remaining &= !connecting[direction];
            }
            if adjacent & !incoming == 0 {
                remaining &= connecting[direction];
            }
        }
        if remaining == 0 {
            return Err("Contradictory trace connections");
        }
        if remaining != options[row][column] {
            options[row][column] = remaining;
            queue.extend(neighbours.into_iter().flatten());
        }
    }

    Ok(())
}

fn resolved_board(options: Options) -> Board {
    options
        .into_iter()
        .map(|row| {
            row.into_iter()
                .map(|options| {
                    if options.count_ones() == 1 {
                        TILES[options.trailing_zeros() as usize].0
                    } else {
                        b'.'
                    }
                })
                .collect()
        })
        .collect()
}

fn solve_board(board: &Board) -> Result<Board, &'static str> {
    let mut options = trace_options(board);
    propagate(&mut options)?;
    Ok(resolved_board(options))
}

fn eliminate_small_loops(options: &mut Options) -> Result<bool, &'static str> {
    let height = options.len();
    let width = options[0].len();
    let total = options.iter().flatten().filter(|&&cell| cell != 1).count();
    if total == 0 {
        return Err("Board must contain traces");
    }
    let mut components = vec![vec![usize::MAX; width]; height];
    let mut sizes = Vec::new();
    let mut stack = Vec::new();

    for (row, cells) in options.iter().enumerate() {
        for (column, &cell) in cells.iter().enumerate() {
            if cell == 1 || components[row][column] != usize::MAX {
                continue;
            }
            let component = sizes.len();
            let mut size = 0;
            let mut closed = true;
            components[row][column] = component;
            stack.push((row, column));

            while let Some((r, c)) = stack.pop() {
                size += 1;
                let forced = TILES
                    .iter()
                    .enumerate()
                    .filter(|&(index, _)| options[r][c] & (1 << index) != 0)
                    .fold(NORTH | EAST | SOUTH | WEST, |forced, (_, &(_, mask, _))| {
                        forced & mask
                    });
                closed &= forced.count_ones() == 2;
                for (direction, neighbour) in
                    neighbours(r, c, height, width).into_iter().enumerate()
                {
                    if forced & (1 << direction) == 0 {
                        continue;
                    }
                    let (nr, nc) = neighbour.ok_or("Trace extends beyond board")?;
                    if components[nr][nc] == usize::MAX {
                        components[nr][nc] = component;
                        stack.push((nr, nc));
                    }
                }
            }
            if closed && size < total {
                return Err("Traces form a smaller closed loop");
            }
            sizes.push(size);
        }
    }

    let mut changed = false;
    for (row, cells) in options.iter_mut().enumerate() {
        for (column, cell) in cells.iter_mut().enumerate() {
            if cell.count_ones() == 1 {
                continue;
            }
            let adjacent = neighbours(row, column, height, width);
            let mut remaining = *cell;
            for (index, &(_, connections, _)) in TILES.iter().enumerate().skip(1) {
                if *cell & (1 << index) == 0 {
                    continue;
                }
                let mut ends = adjacent
                    .iter()
                    .enumerate()
                    .filter(|(direction, _)| connections & (1 << direction) != 0)
                    .filter_map(|(_, &neighbour)| neighbour);
                let (r1, c1) = ends.next().ok_or("Trace must have two neighbours")?;
                let (r2, c2) = ends.next().ok_or("Trace must have two neighbours")?;
                let component = components[r1][c1];
                let loop_size =
                    sizes[component] + usize::from(components[row][column] != component);
                if component == components[r2][c2] && loop_size < total {
                    remaining &= !(1 << index);
                }
            }
            if remaining == 0 {
                return Err("No shape avoids a smaller closed loop");
            }
            if remaining != *cell {
                *cell = remaining;
                changed = true;
            }
        }
    }
    Ok(changed)
}

fn solve_loop(board: &Board) -> Result<Board, &'static str> {
    let mut options = trace_options(board);
    loop {
        propagate(&mut options)?;
        if !eliminate_small_loops(&mut options)? {
            break;
        }
    }
    if options.iter().flatten().any(|cell| cell.count_ones() != 1) {
        return Err("Remaining traces are ambiguous");
    }
    Ok(resolved_board(options))
}

fn print_time(board: &Board) -> u64 {
    board
        .iter()
        .enumerate()
        .map(|(row, tiles)| {
            tiles
                .iter()
                .enumerate()
                .map(|(column, &tile)| {
                    let base = TILES
                        .iter()
                        .find(|&&(symbol, _, _)| tile == symbol)
                        .map_or(0, |&(_, _, time)| time);
                    base * (1 + row as u64 + 1000 * column as u64)
                })
                .sum::<u64>()
        })
        .sum()
}

fn part1(board: &Board) -> Result<u64, &'static str> {
    let repaired = solve_board(board)?;
    Ok(print_time(&repaired))
}

fn part2(board: &Board) -> Result<u64, &'static str> {
    let repaired = solve_loop(board)?;
    Ok(print_time(&repaired))
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [part, path] = args.as_slice() else {
        return Err("Usage: <day> <1|2> <input-file>".into());
    };

    let solve: fn(&Board) -> Result<u64, &'static str> = match part.as_str() {
        "1" => part1,
        "2" => part2,
        _ => return Err("Part must be 1 or 2".into()),
    };

    let input = fs::read_to_string(path)?;
    println!("{}", solve(&parse(&input)?)?);
    Ok(())
}
