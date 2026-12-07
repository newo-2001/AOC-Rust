use itertools::Itertools;
use yuki::errors::NoInput;

use super::colors::{COLORS, Color, InvalidColor};
use crate::SolverResult;

fn parse_colors(input: &str) -> impl ExactSizeIterator<Item=Result<Color, InvalidColor>> {
    input
        .bytes()
        .map(Color::try_from)
}

pub fn solve_part_1(input: &str) -> SolverResult {
    let mut sequence = COLORS
        .iter()
        .cycle()
        // Skip the first element, as the robot effectively starts on the second element
        .skip(1);

    let colors = parse_colors(input);
    let distance: usize = colors.map_ok(|color| sequence
        .by_ref()
        .take_while_inclusive(|&&value| value != color)
        .count()
    ).sum::<Result<usize, InvalidColor>>()?;

    Ok(Box::new(distance))
}

// Oh this one's a doozy:
// We want to maximize the distance of the program.
// We can make this computation trivial with a few key insights:
//   1. It is always optimal to repeat the same color if possible.
//      This will always produce a distance of 6.
//   2. Otherwise, we always want to choose the furthest color from our current one.
//      The optimal program will then look like repeating the current color until it is exhausted,
//      then repeatedly doing the same with the next color. e.g: rroggvv
// The maximum distance that a program made up of these colors can produce is then only a function of:
//   1. The program's length
//   2. The furthest color from the starting color present in the program.
// Namely 6 distance for every color, then subtracting the distance we waste walking to the final color.
// This ultimately makes the entire solution O(N).
pub fn solve_part_2(input: &str) -> SolverResult {
    let colors = parse_colors(input);
    let count = colors.len();

    let max_distance = colors.process_results(|colors| {
        let max_color = colors
            .max_by(Color::cmp)
            .ok_or(NoInput)?;

        let max_distance = count * COLORS.len();
        let lost_distance = max_color as usize;
        Ok::<usize, NoInput>(max_distance - lost_distance)
    })??;    

    Ok(Box::new(max_distance))
}
