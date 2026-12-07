use std::collections::VecDeque;

use itertools::Itertools;

use super::colors::{Color, InvalidColor, COLORS};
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

struct State<'a> {
    instructions: Vec<Color>,
    bar_code: &'a [Option<Color>]
}

fn min_instructions_for_bar_code(bar_code: &[Option<Color>]) -> Vec<Color> {
    let initial_state = State {
        instructions: Vec::new(),
        bar_code
    };

    let mut queue: VecDeque<State> = std::iter::once(initial_state).collect();

    while let Some(State { mut instructions, mut bar_code }) = queue.pop_front() {
        if !instructions.is_empty() {
            let prefix = instructions.iter().cycle();
            let matches_pattern = bar_code
                .iter()
                .zip(prefix)
                .all(|(bar, &inst)| bar.is_none_or(|c| c == inst));

            if matches_pattern {
                return instructions;
            }
        }

        let head = bar_code.split_off_first().copied();
        match head {
            None => return instructions,
            Some(Some(color)) => {
                instructions.push(color);
                queue.push_back(State { instructions, bar_code });
            },
            Some(None) => {
                for color in COLORS {
                        let mut new_instructions = instructions.clone();
                        new_instructions.push(color);
                    queue.push_back(State { instructions: new_instructions, bar_code });
                }
            }
        }
    }

    unreachable!()
}

pub fn solve_part_1(input: &str) -> SolverResult {
    let bar_codes = input
        .lines()
        .map(str::bytes)
        .map(parse_bar_code);

    let result: usize = bar_codes.process_results(|bar_codes| bar_codes
        .map(|bar_code| min_instructions_for_bar_code(&bar_code).len())
        .sum()
    )?;

    Ok(Box::new(result))
}