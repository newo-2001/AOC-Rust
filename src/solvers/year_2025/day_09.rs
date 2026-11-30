use std::{cmp::minmax, collections::VecDeque};

use ahash::{HashSet, HashSetExt};
use anyhow::{Context, Result, anyhow};
use itertools::{Either, Itertools};
use yuki::{errors::NoInput, parsing::parse_lines, spatial::{Coord, Rect, direction}};

use crate::SolverResult;

pub fn solve_part_1(input: &str) -> SolverResult {
    let tiles: Vec<Coord<i64>> = parse_lines(input)?;

    let max_size = tiles
        .into_iter()
        .array_combinations()
        .map(|[a, b]| Rect::new(a, b).surface_area::<u64>())
        .max()
        .ok_or(NoInput)?;

    Ok(Box::new(max_size))
}

struct CompressionSpace<T> {
    rows: Vec<T>,
    cols: Vec<T>
}

impl<T> FromIterator<Coord<T>> for CompressionSpace<T> where
    T: Ord
{
    fn from_iter<I>(iter: I) -> Self where
        I: IntoIterator<Item=Coord<T>>
    {
        let (mut rows, mut cols): (Vec<T>, Vec<T>) = iter
            .into_iter()
            .map(|Coord { x, y }| (x, y))
            .unzip();

        rows.sort_unstable();
        cols.sort_unstable();

        rows.dedup();
        cols.dedup();

        Self { rows, cols }
    }
}

impl<T> CompressionSpace<T> where
    T: Ord
{
    fn compress(&self, point: Coord<T>) -> Coord<usize> {
        let convert = |row: &[T], needle: T| row
            .binary_search(&needle)
            .map_or_else(|idx| idx * 2 + 1, |idx| idx * 2);

        Coord {
            x: convert(&self.rows, point.x),
            y: convert(&self.cols, point.y)
        }
    }
}

fn rasterize_polygon<I>(points: I) -> Result<HashSet<Coord<usize>>> where
    I: IntoIterator<Item=Coord<usize>>,
    I::IntoIter: Clone + ExactSizeIterator
{
    points
        .into_iter()
        .circular_tuple_windows()
        .map(|(from, to)| {
            if from.x == to.x {
                let [min_y, max_y] = minmax(from.y, to.y);
                let edge = (min_y..=max_y).map(move |y| Coord { x: from.x, y });
                Ok(Either::Left(edge))
            } else if from.y == to.y {
                let [min_x, max_x] = minmax(from.x, to.x);
                let edge = (min_x..=max_x).map(move |x| Coord { x, y: from.y });
                Ok(Either::Right(edge))
            } else {
                Err(anyhow!("Edge is not axis aligned"))
            }
        })
        .flatten_ok()
        .collect::<Result<HashSet<Coord<usize>>>>()
}

fn fill_outside(polygon: &HashSet<Coord<usize>>) -> Option<HashSet<Coord<usize>>> {
    let rect = Rect::bounding_rect(polygon.iter().copied())?;
    let mut queue: VecDeque<Coord<usize>> = rect
        .iter_perimeter()
        .filter(|point| !polygon.contains(point))
        .collect();

    let mut outside = HashSet::new();
    while let Some(point) = queue.pop_front() {
        outside.insert(point);

        point
            .neighbours::<direction::Cardinal>()
            .filter(|&point|
                !polygon.contains(&point) &&
                !outside.contains(&point) &&
                rect.contains(point)
            ) 
            .collect_into(&mut queue);
    }

    Some(outside)
}

pub fn solve_part_2(input: &str) -> SolverResult {
    let corners: Vec<Coord<i64>> = parse_lines(input)?;
    let space: CompressionSpace<i64> = corners.iter().copied().collect();

    let compressed_corners = corners
        .iter()
        .map(|&point| space.compress(point));

    let polygon = rasterize_polygon(compressed_corners)?;
    let outside = fill_outside(&polygon).context(NoInput)?;

    let max_contained_rect = corners
        .into_iter()
        .array_combinations()
        .filter_map(|[a, b]| {
            let rect= Rect::new(space.compress(a), space.compress(b));
            
            rect
                .iter_perimeter()
                .all(|point| !outside.contains(&point))
                .then(|| Rect::new(a, b).surface_area::<u64>())
        })
        .max()
        .ok_or(NoInput)?;

    Ok(Box::new(max_contained_rect))
}