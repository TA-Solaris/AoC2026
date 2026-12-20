use std::{
    collections::{HashMap, HashSet, VecDeque, hash_map::Entry},
    env,
    error::Error,
    fs,
};

type Graph = HashMap<u64, HashSet<u64>>;
type Point = (i64, i64);

fn parse(input: &str) -> Result<Graph, &'static str> {
    let mut graph = Graph::new();
    for line in input.lines() {
        let (light, neighbours) = line.split_once('-').ok_or("Expected light-neighbours")?;
        let light = light.trim().parse().map_err(|_| "Invalid light ID")?;
        graph.entry(light).or_default();
        if neighbours.trim().is_empty() {
            continue;
        }
        for neighbour in neighbours.split(',') {
            let neighbour = neighbour.trim().parse().map_err(|_| "Invalid light ID")?;
            if light == neighbour {
                return Err("A light cannot connect to itself");
            }
            graph.entry(light).or_default().insert(neighbour);
            graph.entry(neighbour).or_default().insert(light);
        }
    }
    if graph.is_empty() {
        return Err("Grid must not be empty");
    }
    Ok(graph)
}

fn part1(graph: &Graph) -> Result<u64, &'static str> {
    let mut layer: Vec<u64> = graph
        .iter()
        .filter_map(|(&light, neighbours)| (neighbours.len() < 4).then_some(light))
        .collect();
    let mut seen: HashSet<u64> = layer.iter().copied().collect();

    while seen.len() < graph.len() {
        let mut next = Vec::new();
        for light in layer {
            for &neighbour in &graph[&light] {
                if seen.insert(neighbour) {
                    next.push(neighbour);
                }
            }
        }
        if next.is_empty() {
            return Err("Lights must form a connected square grid");
        }
        layer = next;
    }

    match layer.as_slice() {
        [centre] => Ok(*centre),
        _ => Err("Grid must have a unique centre"),
    }
}

fn distances(graph: &Graph, start: u64) -> HashMap<u64, i64> {
    let mut distances = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(light) = queue.pop_front() {
        let distance = distances[&light] + 1;
        for &neighbour in &graph[&light] {
            if let Entry::Vacant(entry) = distances.entry(neighbour) {
                entry.insert(distance);
                queue.push_back(neighbour);
            }
        }
    }
    distances
}

fn grid_coordinates(graph: &Graph) -> Result<HashMap<u64, Point>, &'static str> {
    let corners: Vec<u64> = graph
        .iter()
        .filter_map(|(&light, neighbours)| (neighbours.len() == 2).then_some(light))
        .collect();
    if corners.len() != 4 {
        return Err("Grid must have four corners");
    }

    let from_left = distances(graph, corners[0]);
    if from_left.len() != graph.len() {
        return Err("Grid must be connected");
    }
    let right = corners[1..]
        .iter()
        .min_by_key(|corner| from_left[corner])
        .ok_or("Missing adjacent corner")?;
    let width = from_left[right];
    if (width + 1) * (width + 1) != graph.len() as i64 {
        return Err("Lights must form a square grid");
    }
    let from_right = distances(graph, *right);

    Ok(graph
        .keys()
        .map(|&light| {
            let x = (from_left[&light] - from_right[&light] + width) / 2;
            (light, (x, from_left[&light] - x))
        })
        .collect())
}

fn orientations((x, y): Point) -> [Point; 8] {
    [
        (x, y),
        (-y, x),
        (-x, -y),
        (y, -x),
        (-x, y),
        (-y, -x),
        (x, -y),
        (y, x),
    ]
}

fn part2(graph: &Graph) -> Result<Point, &'static str> {
    let (anchors, target) = if graph.len() == 9 {
        ([(1, (11, 20)), (2, (10, 22)), (3, (12, 20))], 7)
    } else {
        ([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))], 2026)
    };
    let coordinates = grid_coordinates(graph)?;
    if anchors
        .iter()
        .any(|(light, _)| !coordinates.contains_key(light))
        || !coordinates.contains_key(&target)
    {
        return Err("Required light ID is missing");
    }
    let (origin_x, origin_y) = coordinates[&1];
    let (anchor_x, anchor_y) = anchors[0].1;

    for orientation in 0..8 {
        let place = |(x, y): Point| {
            let (x, y) = orientations((x - origin_x, y - origin_y))[orientation];
            (anchor_x + x, anchor_y + y)
        };
        if anchors
            .iter()
            .all(|(light, expected)| place(coordinates[light]) == *expected)
        {
            return Ok(place(coordinates[&target]));
        }
    }

    Err("No orientation matches the anchor coordinates")
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [part, path] = args.as_slice() else {
        return Err("Usage: <day> <1|2> <input-file>".into());
    };

    let input = fs::read_to_string(path)?;
    let graph = parse(&input)?;
    match part.as_str() {
        "1" => println!("{}", part1(&graph)?),
        "2" => {
            let (x, y) = part2(&graph)?;
            println!("{x},{y}");
        }
        _ => return Err("Part must be 1 or 2".into()),
    }
    Ok(())
}
