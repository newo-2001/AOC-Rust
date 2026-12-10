use anyhow::{Context, Result, anyhow};
use itertools::Itertools;
use nom::{character::{complete::char, complete::u16}, multi::separated_list0, sequence::separated_pair};
use petgraph::graphmap::UnGraphMap;
use yuki::{parsing::{ParserExt, ParsingError, combinators::lines}, spatial::Coord, tuples::swap};

use crate::SolverResult;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
struct NodeId(u16);

type Graph = UnGraphMap<NodeId, ()>;

fn parse_graph(input: &str) -> Result<Graph, ParsingError> {
    let edge_list = separated_list0(char(','), u16);

    let edges = lines(
        separated_pair(u16, char('-'), edge_list)
    ).run(input)?;

    let edges = edges
        .into_iter()
        .flat_map(|(from, edges)| edges
            .into_iter()
            .map(move |to| (NodeId(from), NodeId(to)))
        );

    Ok(Graph::from_edges(edges))
}

fn iter_diagonal(graph: &Graph, start: NodeId) -> impl Iterator<Item=Result<NodeId>> {
    let mut prev: Option<NodeId> = None;
    let mut pos = start;

    let next_diagonal = move || {
        let (up, right) = graph
            .neighbors(pos)
            .filter(|&node| prev.is_none_or(|prev|
                !graph.contains_edge(prev, node)
            ))
            .collect_tuple()?;

        let common_result = graph
            .neighbors(up)
            .filter(|&node| graph.contains_edge(right, node))
            .filter(|&node| node != pos)
            .exactly_one()
            .map_err(|err| anyhow!("Nodes next to a diagonal are expected to share one common neighbour, got: {}", err.count()));

        Some(common_result.inspect(|&common| {
            prev = Some(pos);
            pos = common;
        }))
    };

    std::iter::once(Ok(start)).chain(std::iter::from_fn(next_diagonal))
}

fn corners(graph: &Graph) -> impl Iterator<Item=NodeId> {
    graph.nodes().filter(|&node| graph.edges(node).count() == 2)
}

pub fn solve_part_1(input: &str) -> SolverResult {
    let graph = parse_graph(input)?;
    let diagonal_length = graph.node_count().isqrt();

    let corner = corners(&graph).next().context("Graph did not contain a corner")?;
    let center = iter_diagonal(&graph, corner)
        .nth(diagonal_length / 2)
        .transpose()?
        .context("Diagonal ended prematurely, input might not be a square")?;

    Ok(Box::new(center.0))
}

#[derive(Clone, Copy)]
struct Beacon {
    pos: Coord<i32>,
    node: NodeId
}

#[derive(Debug, Clone, Copy)]
struct Transform {
    rotation: (i32, i32),
    swap: bool
}

impl Transform {
    fn apply(self, pos: Coord<i32>) -> Coord<i32> {
        let (x, y) = if self.swap { swap(pos.into()) } else { pos.into() };
        Coord {
            x: x * self.rotation.0,
            y: y * self.rotation.1
        }
    }
}

pub fn solve_part_2(input: &str) -> SolverResult {
    const TARGET_NODE: NodeId = NodeId(2026); 
    const A: Beacon = Beacon { node: NodeId(1), pos: Coord::new(47, 30) };
    const B: Beacon = Beacon { node: NodeId(2), pos: Coord::new(29, 59) };
    const C: Beacon = Beacon { node: NodeId(3), pos: Coord::new(56, 35) };

    let graph = parse_graph(input)?;

    #[expect(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
    let side_length = graph.node_count().isqrt() as i32;

    let mut corners = corners(&graph);
    let origin = corners.next().context("Graph did not contain a corner, input might not be square")?;
    let d_0 = petgraph::algo::dijkstra(&graph, origin, None, |_| 1i32);

    let (x, y) = corners
        .filter(|pos| d_0[pos] == side_length - 1)
        .collect_tuple()
        .context("Graph did not contain exactly 2 corners orthogonal to the origin, input might not be square")?;

    // We can compute the position of a node on the virtual grid as follows
    // let `P` be the position of the node
    // let `N` be the side length of the square
    // let `d_0` be the distance from `P` to origin `O = (0, 0)`
    // let `d_x` be the distance from `P` to `X = (0, N - 1)`
    // let `d_y` be the distance from `P` to `Y = (N - 1, 0)`
    // 
    // ```
    // dist(O, P) = x + y
    // dist(X, P) = (N - 1 - x) + y
    // dist(Y, P) = (N - 1 - y) + x
    //
    // dist(O, P) - dist(X, P) = 2x - N + 1
    // x = (dist(O, P) - dist(X, P) + N - 1) / 2
    // 
    // dist(O, P) - dist(Y, P) = 2y - N + 1
    // y = (dist(O, P) - dist(Y, P) + N - 1) / 2
    // ```
    let d_x = petgraph::algo::dijkstra(&graph, x, None, |_| 1i32);
    let d_y = petgraph::algo::dijkstra(&graph, y, None, |_| 1i32);
    let node_pos = |node: NodeId| {
        let d_0 = d_0[&node];
        Coord {
            x: (d_0 - d_x[&node] + side_length - 1) / 2,
            y: (d_0 - d_y[&node] + side_length - 1) / 2
        }
    };

    let [a_virtual, b_virtual, c_virtual] = [A, B, C].map(|beacon| node_pos(beacon.node));
    let transform = [(1, 1), (1, -1), (-1, 1), (-1, -1)]
        .into_iter()
        .flat_map(|rotation| [
            Transform { rotation, swap: true },
            Transform { rotation, swap: false }
        ])
        .find(|transform| {
            transform.apply(b_virtual - a_virtual) == B.pos - A.pos &&
            transform.apply(c_virtual - a_virtual) == C.pos - A.pos
        })
        .context("No solution found")?;

    let target_pos = transform.apply(node_pos(TARGET_NODE) - a_virtual) + A.pos;
    Ok(Box::new(format!("{},{}", target_pos.x, target_pos.y)))
}