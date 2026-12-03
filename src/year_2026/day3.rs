use crate::helper::prelude::*;
use itertools::Itertools;
use std::collections::*;

pub fn part_1(input: &str) -> impl std::fmt::Display {
    let g = input.parse::<Grid<char>>().unwrap().map(|c| c == '#');

    g.iter_points()
        .filter(|p| *p.val())
        .map(|p| {
            (1..g.width())
                .filter(|&n| {
                    [Direction8::Right, Direction8::DownRight, Direction8::Down]
                        .into_iter()
                        .all(|dir| {
                            p.move_off(dir.offset().times(n))
                                .is_some_and(|p2| *p2.val())
                        })
                })
                .count()
        })
        .sum::<usize>()
}

#[test]
fn test() {
    let input = "#.###
.##.#
##.##
.#.#.
.##.#";
    let output = 5;
    assert_eq!(part_2(input).to_string(), output.to_string());
}

pub fn part_2(input: &str) -> impl std::fmt::Display {
    let g = input.parse::<Grid<char>>().unwrap().map(|c| c == '#');

    g.iter_points()
        .filter(|p| *p.val())
        .map(|p| {
            // Iterate over all down right offsets from p
            (1..g.width() - p.pos().x)
                .cartesian_product(0..g.height() - p.pos().y)
                .map(|(dx, dy)| Offset {
                    dx: dx as isize,
                    dy: dy as isize,
                })
                .filter(|&o| {
                    std::iter::successors(Some((p, o)), |&(p, o)| {
                        let p = p.move_off(o)?;
                        (*p.val()).then_some((p, o.rotate(Rotation4::Clockwise)))
                    })
                    .take(4)
                    .count()
                        == 4
                })
                .count()
        })
        .sum::<usize>()
}
