use std::collections::hash_map::Entry;

use ahash::{HashMap, HashSet, HashSetExt};
use anyhow::Context;
use itertools::Itertools;
use nom::{character::{complete::char, complete::usize}, combinator::map, multi::separated_list0, sequence::separated_pair};
use thiserror::Error;
use yuki::parsing::{ParserExt, ParsingError, combinators::lines};

use crate::SolverResult;

type Graph = HashMap<usize, HashSet<usize>>;

fn parse_graph(input: &str) -> Result<Graph, ParsingError> {
    let edge_list = map(
        separated_list0(char(','), usize),
        HashSet::from_iter
    );

    let mut graph = map(
        lines(
            separated_pair(usize, char('-'), edge_list)
        ),
        HashMap::from_iter
    ).run(input)?;

    // We need to connect the other direction of the edges to make it non-directional
    let reverse_edges = graph
        .iter()
        .flat_map(|(&to, edges)| edges
            .iter()
            .map(move |&from| (from, to))
        )
        .into_grouping_map_with_hasher(ahash::RandomState::default())
        .collect::<HashSet<usize>>();

    for (from, edges) in reverse_edges {
        match graph.entry(from) {
            Entry::Vacant(entry) => { entry.insert(edges); },
            Entry::Occupied(mut entry) => { entry.get_mut().extend(edges); }
        }
    }

    Ok(graph)
}

fn walk_diagonal(graph: &Graph, start: usize) -> DiagonalIterator<'_> {
    DiagonalIterator { graph, seen: HashSet::new(), pos: start }
}

struct DiagonalIterator<'a> {
    graph: &'a Graph,
    seen: HashSet<usize>,
    pos: usize
}

#[derive(Debug, Error)]
enum DiagonalError {
    #[error("Attempted to walk from non-existent node: {0}")]
    InvalidNode(usize),
    #[error("Node: {from} defines an edge to non-existent node: {to}")]
    InvalidEdge {
        from: usize,
        to: usize
    },
    #[error("The provided graph is not square, nodes: {} and {} share {common_edge_count} unvisited edges, expected: 1", nodes.0, nodes.1)]
    SharedEdgesMismatch {
        nodes: (usize, usize),
        common_edge_count: usize
    }
}

impl Iterator for DiagonalIterator<'_> {
    type Item = Result<usize, DiagonalError>;

    // This is turbo-scuffed
    fn next(&mut self) -> Option<Self::Item> {
        self.seen.insert(self.pos);

        let Some(edges) = self.graph.get(&self.pos) else {
            return Some(Err(DiagonalError::InvalidNode(self.pos)))
        };

        let new_edges = edges.difference(&self.seen);

        // If this fails we have reached the end of the diagonal
        let (&a, &b) = new_edges.collect_tuple()?;
        self.seen.extend([a, b]);
        
        let Some(a_edges) = self.graph.get(&a) else {
            return Some(Err(DiagonalError::InvalidEdge { from: self.pos, to: a }))
        };

        let Some(b_edges) = self.graph.get(&b) else {
            return Some(Err(DiagonalError::InvalidEdge { from: self.pos, to: b }))
        };

        let common_edge = a_edges
            .intersection(b_edges)
            .filter(|&node| !self.seen.contains(node))
            .exactly_one();

        self.pos = match common_edge {
            Ok(common_edge) => *common_edge,
            Err(err) => {
                return Some(Err(DiagonalError::SharedEdgesMismatch {
                    nodes: (a, b),
                    common_edge_count: err.count()
                }));
            }
        };

        Some(Ok(self.pos))
    }
}

pub fn solve_part_1(input: &str) -> SolverResult {
    let graph = parse_graph(input)?;

    let diagonal_length = graph.len().isqrt();

    let corner = graph
        .iter()
        .find_map(|(&node, edges)| {
            (edges.len() == 2).then_some(node)
        }).context("Graph should have at least one corner")?;

    let center = walk_diagonal(&graph, corner)
        .nth(diagonal_length / 2 - 1)
        .context("Unexpected end of diagonal")??;

    Ok(Box::new(center))
}