use crate::helper::prelude::*;
use itertools::Itertools;
use std::collections::*;

fn solve<F, O: Ord>(input: &str, f: F) -> impl std::fmt::Display
where
    F: Fn(usize) -> O,
{
    input
        .lines()
        .map(p::<i64>)
        .counts()
        .into_iter()
        .sorted_by_key(|&(_, n)| f(n))
        .take(3)
        .map(|(id, _)| id)
        .product::<i64>()
}

pub fn part_1(input: &str) -> impl std::fmt::Display {
    solve(input, std::cmp::Reverse)
}

pub fn part_2(input: &str) -> impl std::fmt::Display {
    solve(input, |n| n)
}
