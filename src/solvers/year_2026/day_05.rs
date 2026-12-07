use ahash::HashSet;
use itertools::Itertools;
use nom::{Parser, branch::alt, bytes::complete::tag, character::complete::{char, u16}, combinator::{map, value}, multi::separated_list0, sequence::{preceded, separated_pair}};
use yuki::parsing::{Parsable, ParserExt, ParsingError, ParsingResult, combinators::square_brackets};

use crate::SolverResult;

#[derive(Debug, Clone, Copy)]
enum Instruction {
    Append(u16),
    Multiply(u16),
    Divide(u16),
    Replace {
        from: u16,
        to: u16
    },
    Octal,
    Backspace
}

impl<'a> Parsable<'a> for Instruction {
    fn parse(input: &'a str) -> ParsingResult<'a, Self> {
        let operator = alt((
            value(Self::Octal, tag("oct")),
            value(Self::Backspace, tag("bksp")),
            map(preceded(char('*'), u16), Self::Multiply),
            map(preceded(char('/'), u16), Self::Divide),
            map(
                separated_pair(u16, tag("->"), u16),
                |(from, to)| Self::Replace { from, to }
            ),
            map(u16, Self::Append),
        ));

        square_brackets(operator).parse(input)
    }
}

// Trivial as string operation but let's not allocate a buffer for this
fn replace_digits(num: u16, from: u16, to: u16) -> u16 {
    let num_digits = num.checked_ilog10().unwrap_or(0) + 1;
    (0..num_digits)
        .rev()
        .fold((num, 0), |(remaining, result), exponent| {
            let place_value = 10u16.pow(exponent);
            let digit = remaining / place_value;
            let digit = if digit == from { to } else { digit };

            (remaining % place_value, result * 10 + digit)
        }).1
}

// Trivial as string operation but let's not allocate a buffer for this
fn decimal_to_octal(decimal: u16) -> u16 {
    const NUM_OCT_DIGITS: usize = (u16::BITS as usize).div_ceil(3);
    (0..NUM_OCT_DIGITS)
        .rev()
        .fold(0u16, |acc, digit_index| {
            // We extract each octal digit (3-bits) separately
            let digit = (decimal >> (3 * digit_index)) & 0b111;
            acc.saturating_mul(10).saturating_add(digit)
        })
}

impl Instruction {
    fn apply(self, value: u16) -> u16 {
        let result = match self {
            Self::Append(digit) => value.saturating_mul(10).saturating_add(digit),
            Self::Multiply(factor) => value.saturating_mul(factor),
            Self::Divide(divisor) => value / divisor,
            Self::Backspace => value / 10,
            Self::Octal => decimal_to_octal(value),
            Self::Replace { from, to } => replace_digits(value, from, to)
        };

        // If the operation overflows 4 digits it turns into a no-op
        if result <= 9999 { result } else { value }
    }
}

fn parse_instructions(input: &str) -> Result<Box<[Instruction]>, ParsingError> {
    map(
        separated_list0(char(' '), Instruction::parse),
        Vec::into_boxed_slice
    ).run(input)
}

pub fn solve_part_1(input: &str) -> SolverResult {
    let instructions = parse_instructions(input)?;

    // This is equivalent to `permutations_with_replacements(k)` apparently
    let sequences = std::iter::repeat_n(instructions, 3).multi_cartesian_product();

    let result: u32 = sequences
        .flat_map(|sequence| sequence
            .into_iter()
            .scan(0u16, |num, operator| {
                *num = operator.apply(*num);
                Some(*num)
            })
        )
        .chain(std::iter::once(0))
        .unique()
        .map(u32::from)
        .sum();

    Ok(Box::new(result))
}

fn possible_numbers_with_instructions(instructions: &[Instruction]) -> impl IntoIterator<Item=u16> {
    let mut seen: HashSet<u16> = std::iter::once(0).collect();
    let mut todo = vec![0u16];

    while let Some(num) = todo.pop() {
        for instruction in instructions {
            let num = instruction.apply(num);

            if seen.insert(num) {
                todo.push(num);
            }
        }
    }

    seen
}

pub fn solve_part_2(input: &str) -> SolverResult {
    let instructions = parse_instructions(input)?;
    let numbers = possible_numbers_with_instructions(&instructions);
    let result: u32 = numbers
        .into_iter()
        .map(u32::from)
        .sum();

    Ok(Box::new(result))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_backspace() {
        assert_eq!(31, Instruction::Backspace.apply(312));
        assert_eq!(0, Instruction::Backspace.apply(0));
        assert_eq!(0, Instruction::Backspace.apply(1));
    }

    #[test]
    fn test_octal() {
        assert_eq!(173, Instruction::Octal.apply(123));
        assert_eq!(255, Instruction::Octal.apply(173));
    }

    #[test]
    fn test_replace() {
        assert_eq!(808, Instruction::Replace { from: 1, to: 8 }.apply(101));
        assert_eq!(89, Instruction::Replace { from: 1, to: 9 }.apply(81));
    }
}