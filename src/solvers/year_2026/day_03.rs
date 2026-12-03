use itertools::Itertools;
use thiserror::Error;

use crate::SolverResult;

type Map = Box<[Box<[usize]>]>;

#[derive(Debug, Clone, Copy)]
struct Edge {
    y: usize,
    start_x: usize,
    end_x: usize
}

impl Edge {
    const fn len(self) -> usize {
        self.end_x - self.start_x
    }

    fn is_square(self, map: &Map) -> bool {
        // We only have to check the row len() under us for the same edge
        let row = self.y + self.len();

        map.get(row)
            .is_some_and(|row| {
                // The slices are naturally sorted so we can binary search
                row.binary_search(&self.start_x).is_ok() &&
                row.binary_search(&self.end_x).is_ok()
            })
    }
}

#[derive(Debug, Error)]
#[error("Invalid tile in input: {}", char::from(*.0))]
struct InvalidTile(u8);

fn parse_row(input: impl IntoIterator<Item=u8>) -> Result<Box<[usize]>, InvalidTile> {
    input
        .into_iter()
        .enumerate()
        .filter_map(|(pos, char)| match char {
            b'.' => None,
            b'#' => Some(Ok(pos)),
            char => Some(Err(InvalidTile(char)))
        })
        .collect()
}

pub fn solve_part_1(input: &str) -> SolverResult {
    let map: Map = input
        .lines()
        .map(|line| parse_row(line.bytes()))
        .try_collect()?;

    let edges = map
        .iter()
        .enumerate()
        .flat_map(|(y, row)| row
            .iter()
            .array_combinations::<2>()
            .map(move |[&start_x, &end_x]| Edge { y, start_x, end_x })
        );
    
    let squares = edges
        .into_iter()
        .filter(|edge| edge.is_square(&map))
        .count();

    Ok(Box::new(squares))
}