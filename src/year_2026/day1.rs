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

fn solve_fast(input: &str) -> impl std::fmt::Display {
    let mut counts = [0u8; 900];

    let mut maxids = [0; 3];

    for n in input.bytes().array_chunks::<4>().map(|[h, t, o, _]| {
        ((h - b'1') as usize) * 100 + ((t - b'0') as usize) * 10 + ((o - b'0') as usize)
    }) {
        counts[n] += 1;
        if !maxids.contains(&n) {
            for i in 0..3 {
                if counts[n] > counts[maxids[i]] {
                    maxids[i] = n;
                    break;
                }
            }
        }
    }

    maxids.map(|n| n + 100).into_iter().product::<usize>()
}

pub fn part_1(input: &str) -> impl std::fmt::Display {
    //solve(input, std::cmp::Reverse)
    solve_fast(input)
}

pub fn part_2(input: &str) -> impl std::fmt::Display {
    solve(input, |n| n)
}
