use anyhow::{anyhow, Context, Result};
use itertools::Itertools;
use nom::{character::{complete::char, complete::u32}, multi::separated_list0, sequence::separated_pair};
use petgraph::{graphmap::UnGraphMap, visit::{VisitMap, Visitable}};
use yuki::parsing::{ParserExt, ParsingError, combinators::lines};

use crate::SolverResult;

type Graph = UnGraphMap<u32, ()>;

fn parse_graph(input: &str) -> Result<Graph, ParsingError> {
    let edge_list = separated_list0(char(','), u32);

    let edges = lines(
        separated_pair(u32, char('-'), edge_list)
    ).run(input)?;

    let edges = edges
        .into_iter()
        .flat_map(|(from, edges)| edges
            .into_iter()
            .map(move |to| (from, to))
        );

    Ok(Graph::from_edges(edges))
}

fn walk_diagonal(graph: &Graph, start: u32, steps: usize) -> Result<u32> {
    let mut visited = graph.visit_map();
    let mut pos = start;

    for _ in 0..steps {
        let neighbours = graph.neighbors(pos);
        visited.visit(pos);

        let (a, b) = neighbours
            .filter(|neighbour| !visited.is_visited(neighbour))
            .collect_tuple()
            .context("Diagonal walk encountered node without exactly 2 unvisited neighbours")?;

        visited.visit(a);
        visited.visit(b);

        pos = graph
            .neighbors(a)
            .filter(|node| graph.neighbors(b).contains(node))
            .filter(|node| !visited.is_visited(node))
            .exactly_one()
            .map_err(|err| anyhow!("Diagonal walk encountered two nodes that did not share exactly one unvisited neighbour, got: {}", err.count()))?;
    }
    
    Ok(pos)
}

pub fn solve_part_1(input: &str) -> SolverResult {
    let graph = parse_graph(input)?;
    let diagonal_length = graph.node_count().isqrt();

    let corner = graph
        .nodes()
        .find(|&node| graph.edges(node).count() == 2)
        .context("Graph did not have a node with exactly 2 edges")?;

    let center = walk_diagonal(&graph, corner, diagonal_length / 2)?;

    Ok(Box::new(center))
}