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

fn dist(cur: usize, next: usize) -> usize {
    (5 + next - cur) % 6 + 1
}

pub fn part_1(input: &str) -> impl std::fmt::Display {
    input
        .trim()
        .chars()
        .map(read)
        .fold(0, |count, cmd| count + dist(count % 6, cmd))
}

#[test]
fn test() {
    let input = "rybryb";
    let output = 32;
    assert_eq!(part_2(input).to_string(), output.to_string());
}

pub fn part_2(input: &str) -> impl std::fmt::Display {
    let counts = input.trim().chars().map(read).counts();

    (1..=5)
        .rev()
        .filter(|n| counts.contains_key(n))
        .fold(6 * counts[&0], |count, next| {
            count + 6 * (counts[&next] - 1) + dist(count % 6, next)
        })
}
