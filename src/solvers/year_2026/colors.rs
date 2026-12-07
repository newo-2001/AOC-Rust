use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Color {
    Red    = 0,
    Orange = 5,
    Yellow = 4,
    Green  = 3,
    Blue   = 2,
    Violet = 1
}

#[derive(Debug, Error)]
#[error("Invalid color: {}", char::from(*.0))]
pub struct InvalidColor(u8);

impl TryFrom<u8> for Color {
    type Error = InvalidColor;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        Ok(match value {
            b'r' => Self::Red,
            b'o' => Self::Orange,
            b'y' => Self::Yellow,
            b'g' => Self::Green,
            b'b' => Self::Blue,
            b'v' => Self::Violet,
            value => return Err(InvalidColor(value))
        })
    }
}

pub const COLORS: [Color; 6] = [
    Color::Red, Color::Orange, Color::Yellow,
    Color::Green, Color::Blue, Color::Violet
];