use ahash::HashSet;
use itertools::Itertools;
use num::Integer;
use thiserror::Error;
use yuki::spatial::Coord;

use crate::SolverResult;

#[derive(Debug, Clone, Copy)]
struct AxisAlignedEdge {
    y: usize,
    start_x: usize,
    end_x: usize
}

impl AxisAlignedEdge {
    const fn len(self) -> usize {
        self.end_x.abs_diff(self.start_x)
    }

    fn is_square(self, map: &[Box<[usize]>]) -> bool {
        // We only have to check the row len() under us for the same edge
        let row = self.y + self.len();

        map.get(row).is_some_and(|row| {
            // The slices are naturally sorted so we can binary search
            row.binary_search(&self.start_x).is_ok() &&
            row.binary_search(&self.end_x).is_ok()
        })
    }
}

#[derive(Debug, Error)]
#[error("Invalid tile in input: {}", char::from(*.0))]
struct InvalidTile(u8);

fn parse_row(input: impl IntoIterator<Item=u8>) -> impl Iterator<Item=Result<usize, InvalidTile>> {
    input
        .into_iter()
        .enumerate()
        .filter_map(|(pos, char)| match char {
            b'.' => None,
            b'#' => Some(Ok(pos)),
            char => Some(Err(InvalidTile(char)))
        })
}

fn parse_map(input: &str) -> impl Iterator<Item=impl Iterator<Item=Result<usize, InvalidTile>>> {
    input
        .lines()
        .map(|line| parse_row(line.bytes()))
}

pub fn solve_part_1(input: &str) -> SolverResult {
    let map: Box<[Box<[usize]>]> = parse_map(input)
        .map(Itertools::try_collect)
        .try_collect()?;

    let edges = map
        .iter()
        .enumerate()
        .flat_map(|(y, row)| row
            .iter()
            .array_combinations::<2>()
            .map(move |[&start_x, &end_x]| AxisAlignedEdge { y, start_x, end_x })
        );
    
    let squares = edges
        .into_iter()
        .filter(|edge| edge.is_square(&map))
        .count();

    Ok(Box::new(squares))
}

#[derive(Debug, Clone, Copy)]
struct Edge {
    start: Coord<usize>,
    end: Coord<usize>
}

impl Edge {
    // We assume the edge spans the diagonal of the square
    fn is_square(self, map: &HashSet<Coord<usize>>) -> bool {
        let [start, end] = std::cmp::minmax_by(self.start, self.end, Coord::cmp_reading_order);

        // Compute the direction of diagonal
        let diagonal = end.try_cast::<isize>().unwrap() - start.try_cast::<isize>().unwrap();

        if (diagonal.x + diagonal.y).is_odd() {
            return false;
        }

        // Compute the orthogonal diagonal by rotating diagonal
        let orthogonal = Coord::new(diagonal.y, -diagonal.x);

        let offset = (-orthogonal + diagonal) / 2;
        let other_corners = [
            start.add_signed(offset),
            end.add_signed(-offset)
        ];

        other_corners
            .into_iter()
            .all(|corner| corner.is_some_and(|corner| {
                map.contains(&corner)
            }))
    }
}

pub fn solve_part_2(input: &str) -> SolverResult {
    let map: HashSet<Coord<usize>> = parse_map(input)
        .enumerate()
        .flat_map(|(y, row)| {
            row.map_ok(move |x| Coord::new(x, y))
        })
        .try_collect()?;

    let squares = map
        .iter()
        .array_combinations::<2>()
        .map(|[&start, &end]| Edge { start, end })
        .filter(|edge| edge.is_square(&map))
        .count() / 2;

    Ok(Box::new(squares))
}