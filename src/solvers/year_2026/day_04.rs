use std::collections::VecDeque;

use itertools::Itertools;
use thiserror::Error;

use crate::SolverResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}

#[derive(Debug, Error)]
#[error("Invalid color: {}", char::from(*.0))]
struct InvalidColor(u8);

const fn parse_color(char: u8) -> Result<Option<Color>, InvalidColor> {
    Ok(Some(match char {
        b'r' => Color::Red,
        b'o' => Color::Orange,
        b'y' => Color::Yellow,
        b'g' => Color::Green,
        b'b' => Color::Blue,
        b'v' => Color::Violet,
        b'?' => return Ok(None),
        char => return Err(InvalidColor(char))
    }))
}

type BarCode = Box<[Option<Color>]>;

fn parse_bar_code(input: &str) -> Result<BarCode, InvalidColor> {
    input
        .bytes()
        .map(parse_color)
        .collect()
}

const COLORS: [Color; 6] = [
    Color::Red, Color::Orange, Color::Yellow,
    Color::Green, Color::Blue, Color::Violet
];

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
                COLORS
                    .iter()
                    .map(|&color| {
                        let mut new_instructions = instructions.clone();
                        new_instructions.push(color);
                        State { instructions: new_instructions, bar_code }
                    }).collect_into(&mut queue);
            }
        }
    }

    unreachable!()
}

pub fn solve_part_1(input: &str) -> SolverResult {
    let bar_codes = input
        .lines()
        .map(parse_bar_code);

    let result: usize = bar_codes.process_results(|bar_codes| bar_codes
        .map(|bar_code| min_instructions_for_bar_code(&bar_code).len())
        .sum()
    )?;

    Ok(Box::new(result))
}