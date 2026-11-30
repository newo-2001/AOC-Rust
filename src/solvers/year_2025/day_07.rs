use std::{cmp::Ordering, collections::BTreeSet, iter::once};

use ahash::{HashMap, HashMapExt, HashSet, HashSetExt};
use anyhow::{Result, Context};
use yuki::{iterators::Enumerate2D, spatial::Coord};

use crate::SolverResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct OrdCoord(yuki::spatial::Coord<i32>);

impl Ord for OrdCoord {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp_reading_order(&other.0)
    }
}

impl PartialOrd for OrdCoord {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn parse_splitters(input: &str) -> BTreeSet<OrdCoord> {
    input
        .lines()
        .map(|line| line.chars())
        .enumerate2d()
        .filter(|&(_, c)| c == '^')
        .map(|(pos, _)| OrdCoord(pos.try_cast::<i32>().unwrap()))
        .collect()
}

fn find_start(input: &str) -> Result<OrdCoord> {
    input
        .lines()
        .map(|line| line.chars())
        .enumerate2d()
        .find_map(|(pos, c)|
           (c == 'S').then(|| OrdCoord(pos.try_cast::<i32>().unwrap()))
        )
        .context("Input does not contain a starting position")
}

fn split_beam(pos: OrdCoord) -> [OrdCoord; 2]{
    [ Coord::new(-1, 0), Coord::new(1, 0) ]
        .map(move |offset| OrdCoord(pos.0 + offset))
}

fn count_splits(splitters: &BTreeSet<OrdCoord>, start: OrdCoord) -> u32 {
    let mut beams: BTreeSet<OrdCoord> = once(start).collect();
    let mut seen = HashSet::<OrdCoord>::new();
    let mut num_splits: u32 = 0;

    let Some(&last_splitter) = splitters.last() else { return num_splits; };

    while let Some(mut beam) = beams.pop_first() {
        while beam <= last_splitter {
            if !seen.insert(beam) { break; }

            if splitters.contains(&beam) {
                beams.extend(split_beam(beam));
                num_splits += 1;

                break;
            }

            beam.0.y += 1;
        }
    }

    num_splits
}

pub fn solve_part_1(input: &str) -> SolverResult {
    let splitters = parse_splitters(input);
    let start = find_start(input)?;
    let splits = count_splits(&splitters, start);

    Ok(Box::new(splits))
}

fn count_timelines(splitters: &BTreeSet<OrdCoord>, start: OrdCoord) -> u64 {
    let mut beams: Vec<OrdCoord> = once(start).collect();
    let mut cache = HashMap::<OrdCoord, u64>::new();

    let Some(&last_splitter) = splitters.last() else { return 1; };

    while let Some(origin) = beams.pop() {
        let mut beam = origin;

        loop {
            if beam > last_splitter {
                cache.insert(origin, 1);
                break;
            } else if splitters.contains(&beam) {
                let splits = split_beam(beam);
                let timelines: Option<u64> = splits
                    .iter()
                    .map(|split| cache.get(split))
                    .sum();

                match timelines {
                    Some(timelines) => {
                        cache.insert(origin, timelines);
                    },
                    None => {
                        beams.extend(once(origin).chain(splits));
                    }
                }

                break;
            }

            beam.0.y += 1;
        }
    }

    cache[&start]
}

pub fn solve_part_2(input: &str) -> SolverResult {
    let splitters = parse_splitters(input);
    let start = find_start(input)?;
    let timelines = count_timelines(&splitters, start);

    Ok(Box::new(timelines))
}