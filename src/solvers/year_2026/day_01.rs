use std::num::ParseIntError;

use crate::SolverResult;

use anyhow::Context;
use itertools::Itertools;
use yuki::tuples::fst;

fn parse_ids(input: &str) -> impl Iterator<Item=Result<u32, ParseIntError>> {
    input
        .lines()
        .map(str::parse::<u32>)
}

// We are only interested in a summary of the data
// Dont allocate memory for all the elements
fn ids_sorted_by_count<E>(
    ids: impl IntoIterator<Item=Result<u32, E>>
) -> Result<impl DoubleEndedIterator<Item=u32>, E> {
    let hasher = ahash::RandomState::default();
    let counts = ids
        .into_iter()
        .process_results(|ids|
            ids.counts_with_hasher(hasher)
        )?;

    let sorted_ids = counts
        .into_iter()
        .sorted_by_key(|&(_, counts)| counts)
        .map(fst);

    Ok(sorted_ids)
}

fn compute_result(ids: impl Iterator<Item=u32>) -> anyhow::Result<u32> {
    ids
        .take(3)
        .reduce(std::ops::Mul::mul)
        .context("Not enough items in input")
}

pub fn solve_part_1(input: &str) -> SolverResult {
    let ids = parse_ids(input);
    let sorted_ids = ids_sorted_by_count(ids)?.rev();
    let result = compute_result(sorted_ids)?;

    Ok(Box::new(result))
}

pub fn solve_part_2(input: &str) -> SolverResult {
    let ids = parse_ids(input);
    let sorted_ids = ids_sorted_by_count(ids)?;
    let result = compute_result(sorted_ids)?;

    Ok(Box::new(result))
}