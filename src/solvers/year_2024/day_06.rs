use ahash::{HashSet, HashSetExt};
use itertools::Itertools;
use rayon::iter::{IntoParallelIterator, ParallelIterator};
use yuki::{iterators::Enumerate2D, spatial::{direction, Directions, Rect, Coord}, tuples::fst};
use anyhow::{anyhow, Result};

use crate::SolverResult;

type State = (Coord<usize>, direction::Cardinal);

#[derive(Clone)]
struct Grid {
    objects: HashSet<Coord<usize>>,
    area: Rect<usize>
}

fn parse_grid(input: &str) -> Result<(Grid, State)> {
    let objects = input
        .lines()
        .map(str::chars)
        .enumerate2d()
        .filter(|(_, char)| *char == '#')
        .map(fst)
        .collect();

    let initial_state = input
        .lines()
        .map(str::chars)
        .enumerate2d()
        .filter_map(|(pos, char)| {
            match char {
                '^' => Some(direction::Cardinal::North),
                'v' => Some(direction::Cardinal::South),
                '<' => Some(direction::Cardinal::West),
                '>' => Some(direction::Cardinal::East),
                _ => None
            }
            .map(|direction| (pos, direction))
        })
        .exactly_one()
        .map_err(|_| anyhow!("Not exactly one starting point in input"))?;

    let height = input.lines().count();
    let width = input.lines()
        .next()
        .unwrap_or_default()
        .chars()
        .count();

    let grid = Grid {
        objects,
        area: Rect::from_dimensions(width, height)
    };

    Ok((grid, initial_state))
}

fn walk(grid: &Grid, mut state: State) -> Option<HashSet<Coord<usize>>> {
    let mut seen: HashSet<Coord<usize>> = HashSet::new();
    let mut seen_states: HashSet<State> = HashSet::new();

    while grid.area.contains(state.0) {
        let (pos, direction) = state;
        seen.insert(pos);
        if !seen_states.insert(state) { return None; }

        let mut next_direction = direction;
        let Some(mut next_pos) = pos.add_signed(direction.vector()) else { break };

        while grid.objects.contains(&next_pos) {
            next_direction = next_direction.turn(direction::Rotation::Clockwise);
            next_pos = pos.add_signed(next_direction.vector()).unwrap();
        };

        state = (next_pos, next_direction);
    }

    Some(seen)
}

pub fn solve_part_1(input: &str) -> SolverResult {
    let (grid, state) = parse_grid(input)?;
    let locations = walk(&grid, state).unwrap();

    Ok(Box::new(locations.len()))
}

pub fn solve_part_2(input: &str) -> SolverResult {
    let (grid, state) = parse_grid(input)?;
    let mut locations = walk(&grid, state).unwrap();
    locations.remove(&state.0);

    let loops = locations
        .into_par_iter()
        .filter(|&location| {
            let mut grid = grid.clone();
            grid.objects.insert(location);

            walk(&grid, state).is_none()
        })
        .count();

    Ok(Box::new(loops))
}