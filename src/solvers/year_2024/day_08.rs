use itertools::Itertools;
use num::Integer;
use yuki::{iterators::Enumerate2D, spatial::{Rect, Coord}};

use crate::SolverResult;

#[derive(Clone, Copy)]
struct Antenna {
    frequency: char,
    position: Coord<i32>
}

struct Grid {
    antennas: Vec<Antenna>,
    area: Rect<i32>
}

fn parse_grid(input: &str) -> Grid {
    let antennas = input
        .lines()
        .map(str::chars)
        .enumerate2d()
        .filter(|(_, char)| *char != '.')
        .map(|(point, char)| Antenna {
            position: point.try_cast::<i32>().unwrap(),
            frequency: char
        })
        .collect();

    let height = input.lines().count();
    let width = input
        .lines()
        .next()
        .map_or_default(|line| line.chars().count());

    #[expect(clippy::cast_possible_wrap, clippy::cast_possible_truncation)]
    let bottom_right = Coord::new(width as i32, height as i32) - Coord::one();
    let area = Rect::new(Coord::zero(), bottom_right);

    Grid { antennas, area }
}

impl Grid {
    fn count_antinodes<F, I>(&self, antinode_producer: F) -> usize where
        F: Fn(Coord<i32>, Coord<i32>) -> I,
        I: IntoIterator<Item=Coord<i32>>
    {
        self.antennas
            .iter()
            .into_group_map_by(|antenna| antenna.frequency)
            .into_values()
            .flat_map(|locations| locations
                .into_iter()
                .map(|antenna| antenna.position)
                .array_combinations()
                .flat_map(|[a, b]| antinode_producer(a, b))
            )
            .filter(|&point| self.area.contains(point))
            .unique()
            .count()
    }
}

#[expect(clippy::unnecessary_wraps)]
pub fn solve_part_1(input: &str) -> SolverResult {
    let grid = parse_grid(input);
    let antinodes = grid.count_antinodes(|a, b| {
        let offset = a - b;
        [ a + offset, b - offset ]
    });

    Ok(Box::new(antinodes))
}

#[expect(clippy::unnecessary_wraps)]
pub fn solve_part_2(input: &str) -> SolverResult {
    let grid = parse_grid(input);
    let antinodes = grid.count_antinodes(|a, b| {
        let offset = a - b;

        // Find distance between points on the line that
        // match up with the grid lines
        let gcd = offset.x.gcd(&offset.y);
        let direction = offset / gcd;

        // Cast rays in both directions from one of the points
        // until they run of the grid
        let positive = (0..)
            .map(|distance| a - direction * distance)
            .take_while(|&pos| grid.area.contains(pos));

        let negative = (0..)
            .map(|distance| a + direction * distance)
            .take_while(|&pos| grid.area.contains(pos));

        positive
            .chain(negative)
            .collect_vec()
    });

    Ok(Box::new(antinodes))
}