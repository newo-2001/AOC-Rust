use std::{cmp::Ordering, collections::VecDeque, convert::identity, iter::once};

use ahash::{HashSet, HashSetExt};
use nom::{character::complete::{char, u16}, sequence::separated_pair, Parser};
use yuki::{errors::NoSolution, parsing::{combinators::lines, ParserExt, ParsingResult}, spatial::{Rect, direction, Coord}};

use crate::SolverResult;

fn parse_byte(input: &str) -> ParsingResult<'_, Coord<usize>> {
    separated_pair(
        u16,
        char(','),
        u16
    )
    .map(|(x, y)| Coord { x: x.into(), y: y.into() })
    .parse(input)
}

#[derive(Debug, Clone, Copy)]
struct State {
    position: Coord<usize>,
    steps: usize
}

fn minimal_steps(grid: &HashSet<Coord<usize>>, from: Coord<usize>, to: Coord<usize>, rect: Rect<usize>) -> Option<usize> {
    let mut seen = HashSet::<Coord<usize>>::new();
    let mut queue: VecDeque<State> = once(State { position: from, steps: 0 }).collect();

    while let Some(state) = queue.pop_front() {
        if !seen.insert(state.position) { continue; }
        if state.position == to { return Some(state.steps); }

        state.position
            .neighbours::<direction::Cardinal>()
            .filter(|&pos| rect.contains(pos) && !grid.contains(&pos))
            .map(|position| State { position, steps: state.steps + 1 })
            .collect_into(&mut queue);
    }

    None
}

const DIMENSIONS: usize = 71;

pub fn solve_part_1(input: &str) -> SolverResult {
    let bytes = lines(parse_byte).run(input)?
        .into_iter()
        .take(1024)
        .collect();

    let area = Rect::from_dimensions(DIMENSIONS, DIMENSIONS);
    let steps = minimal_steps(&bytes, Coord::zero(), Coord::new(DIMENSIONS - 1, DIMENSIONS - 1), area)
        .ok_or(NoSolution)?;

    Ok(Box::new(steps))
}

pub fn solve_part_2(input: &str) -> SolverResult {
    let bytes = lines(parse_byte).run(input)?;
    let area = Rect::from_dimensions(DIMENSIONS, DIMENSIONS);

    let index = (0..bytes.len())
        .collect::<Vec<_>>()
        .binary_search_by(|&i| {
            let grid: HashSet<Coord<usize>> = bytes[0..=i].iter().copied().collect();
            let steps = minimal_steps(&grid, Coord::zero(), Coord::new(DIMENSIONS - 1, DIMENSIONS - 1), area);
            match steps {
                None => Ordering::Greater,
                Some(_) => Ordering::Less
            }
        })
        .unwrap_or_else(identity);

    let result = bytes[index];
    Ok(Box::new(format!("{},{}", result.x, result.y)))
}