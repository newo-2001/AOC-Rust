use nom::{Parser, character::complete::char, combinator::value};
use yuki::{iterators::Enumerate2D, parsing::{Parsable, ParsingResult, parse}, spatial::{DenseGrid, Coord, direction}};

use crate::SolverResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Paper,
    Air
}

impl Parsable<'_> for Tile {
    fn parse(input: &str) -> ParsingResult<'_, Self> {
        Parser::or(
            value(Self::Paper, char('@')),
            value(Self::Air, char('.'))
        ).parse(input)
    }
}

fn accessible_rolls(grid: &DenseGrid<Tile>) -> impl Iterator<Item=Coord<usize>> {
    grid
        .iter_rows()
        .enumerate2d()
        .filter_map(|(point, tile)| (*tile == Tile::Paper).then_some(point))
        .filter(|point| point
            .neighbours::<direction::Compass>()
            .filter(|&pos| matches!(grid.get(pos), Some(Tile::Paper)))
            .count() < 4
        )
}

pub fn solve_part_1(input: &str) -> SolverResult {
    let grid: DenseGrid<Tile> = parse(input)?;

    Ok(Box::new(accessible_rolls(&grid).count()))
}

pub fn solve_part_2(input: &str) -> SolverResult {
    let mut grid: DenseGrid<Tile> = parse(input)?;
    let mut total_removable_rolls = 0;

    loop {
        let positions: Box<[Coord<usize>]> = accessible_rolls(&grid).collect();

        for &pos in &positions {
            grid[pos] = Tile::Air;
        }

        match positions.len() {
            0 => return Ok(Box::new(total_removable_rolls)),
            removed => total_removable_rolls += removed
        }
    }
}