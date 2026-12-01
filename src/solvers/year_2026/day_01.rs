use std::num::ParseIntError;

use crate::SolverResult;

use anyhow::Context;
use itertools::Itertools;
use yuki::tuples::fst;

fn parse_ids(input: &str) -> Result<Box<[u32]>, ParseIntError> {
    input
        .lines()
        .map(str::parse::<u32>)
        .try_collect()
}

fn sorted_counts(ids: impl IntoIterator<Item=u32>) -> impl DoubleEndedIterator<Item=u32> {
    ids
        .into_iter()
        .counts()
        .into_iter()
        .sorted_by_key(|&(_, counts)| counts)
        .map(fst)
}

fn compute_result(ids: impl Iterator<Item=u32>) -> anyhow::Result<u32> {
    ids
        .take(3)
        .reduce(std::ops::Mul::mul)
        .context("Not enough items in input")
}

pub fn solve_part_1(input: &str) -> SolverResult {
    let ids = parse_ids(input)?;
    let counts_by_id = sorted_counts(ids).rev();
    let result = compute_result(counts_by_id)?;

    Ok(Box::new(result))
}

pub fn solve_part_2(input: &str) -> SolverResult {
    let ids = parse_ids(input)?;
    let counts_by_id = sorted_counts(ids);
    let result = compute_result(counts_by_id)?;

    Ok(Box::new(result))
}