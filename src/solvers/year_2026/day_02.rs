use itertools::Itertools;
use thiserror::Error;

use crate::SolverResult;

#[derive(Clone, Copy, PartialEq, Eq)]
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
struct ColorError(u8);

impl TryFrom<u8> for Color {
    type Error = ColorError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            b'r' => Self::Red,
            b'o' => Self::Orange,
            b'y' => Self::Yellow,
            b'g' => Self::Green,
            b'b' => Self::Blue,
            b'v' => Self::Violet,
            value => return Err(ColorError(value))
        })
    }
}

const SEQUENCE: [Color; 6] = [
    Color::Red, Color::Orange, Color::Yellow,
    Color::Green, Color::Blue, Color::Violet
];

pub fn solve_part_1(input: &str) -> SolverResult {
    let mut sequence = SEQUENCE
        .iter()
        .cycle()
        // Skip the first element, as the robot effectively starts on the second element
        .skip(1);

    let colors = input
        .bytes()
        .map(Color::try_from);

    let distance: usize = colors.map_ok(|color| sequence
        .by_ref()
        .take_while_inclusive(|&&value| value != color)
        .count()
    ).sum::<Result<usize, ColorError>>()?;

    Ok(Box::new(distance))
}