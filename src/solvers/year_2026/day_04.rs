use itertools::Itertools;

use super::colors::{Color, InvalidColor};
use crate::SolverResult;

fn parse_color(char: u8) -> Result<Option<Color>, InvalidColor> {
    match char {
        b'?' => Ok(None),
        char => Color::try_from(char).map(Option::Some)
    }
}

type BarCode = Box<[Option<Color>]>;

fn parse_bar_code(input: impl IntoIterator<Item=u8>) -> Result<BarCode, InvalidColor> {
    input
        .into_iter()
        .map(parse_color)
        .collect()
}

fn has_period(bar_code: &[Option<Color>], period: usize) -> bool {
    // We check every offset in the period separately for equality
    (0..period).all(|index| bar_code
        .iter()
        .skip(index)
        .step_by(period)
        .flatten()
        .all_equal()
    )
}

fn min_instruction_len_for_bar_code(bar_code: &[Option<Color>]) -> usize {
    (1..=bar_code.len())
        .find(|&period| has_period(bar_code, period))
        .expect("The full barcode length is always a valid period")
}

pub fn solve_part_1(input: &str) -> SolverResult {
    let bar_codes = input
        .lines()
        .map(str::bytes)
        .map(parse_bar_code);

    let result: usize = bar_codes.process_results(|bar_codes| bar_codes
        .map(|bar_code| min_instruction_len_for_bar_code(&bar_code))
        .sum()
    )?;

    Ok(Box::new(result))
}

pub fn solve_part_2(input: &str) -> SolverResult {
    let bytes = input
        .bytes()
        .filter(|&byte| byte != b'\n');

    let bar_code = parse_bar_code(bytes)?;

    let result = min_instruction_len_for_bar_code(&bar_code);
    Ok(Box::new(result))
}