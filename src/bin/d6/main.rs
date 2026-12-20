use std::{
    collections::{HashMap, HashSet},
    env,
    error::Error,
    fs,
};

type Graph = HashMap<u64, HashSet<u64>>;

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

fn part2(_graph: &Graph) -> Result<u64, &'static str> {
    todo!("Solve part 2")
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [part, path] = args.as_slice() else {
        return Err("Usage: <day> <1|2> <input-file>".into());
    };

    let solve: fn(&Graph) -> Result<u64, &'static str> = match part.as_str() {
        "1" => part1,
        "2" => part2,
        _ => return Err("Part must be 1 or 2".into()),
    };

    let input = fs::read_to_string(path)?;
    let graph = parse(&input)?;
    println!("{}", solve(&graph)?);
    Ok(())
}
