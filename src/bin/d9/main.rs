use std::{collections::VecDeque, env, error::Error, fs};

type Board = Vec<Vec<u8>>;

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

fn solve_board(board: &Board) -> Result<Board, &'static str> {
    let height = board.len();
    let width = board[0].len();
    let mut options: Vec<Vec<u8>> = board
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
        .collect();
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
        let neighbours = [(-1, 0), (0, 1), (1, 0), (0, -1)].map(|(dr, dc)| {
            row.checked_add_signed(dr)
                .zip(column.checked_add_signed(dc))
                .filter(|&(r, c)| r < height && c < width)
        });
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

    Ok(options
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
        .collect())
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

fn part2(_board: &Board) -> Result<u64, &'static str> {
    todo!("Solve part 2")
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
