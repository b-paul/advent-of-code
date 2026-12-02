use crate::helper::prelude::*;
use itertools::Itertools;
use std::collections::*;

fn read(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    }
}

pub fn part_1(input: &str) -> impl std::fmt::Display {
    input
        .trim()
        .chars()
        .map(read)
        .fold((0, 0), |(cur, count), cmd| {
            (cmd, count + (5 + cmd - cur) % 6 + 1)
        })
        .1
}

#[test]
fn test() {
    let input = "rybryb";
    let output = 32;
    assert_eq!(part_2(input).to_string(), output.to_string());
}

pub fn part_2(input: &str) -> impl std::fmt::Display {
    let counts = input.trim().chars().map(read).counts();

    6 * counts[&0]
        + (1..=5)
            .rev()
            .fold((0, 0), |(pos, count), next| {
                if counts.contains_key(&next) {
                    (next, count + 6 * (counts[&next]-1) + (5 + next - pos) % 6 + 1)
                } else {
                    (pos, count)
                }
            })
            .1
}
