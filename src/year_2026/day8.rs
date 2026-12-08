use crate::helper::prelude::*;
use itertools::Itertools;
use std::collections::*;

fn char_at(seed: &str, k: usize) -> &str {
    if k-1 < seed.len() {
        return &seed[k-1..k];
    }
    // at step 0, len = |seed|
    // at step n, len = |seed| + 1 + 2 + ... + n
    // if we want char k, want n such that k in [|seed + n(n-1)/2 + 1, |seed| + n(n+1)/2]
    let n = ((-1. + (1. + 8. * (k - seed.len()) as f64).sqrt())/2.).ceil() as usize;
    let off = k - seed.len() - n*(n-1)/2 + 1;
    let rev_off = n+1-off;
    char_at(seed, n + rev_off)
}


pub fn part_1(input: &str) -> impl std::fmt::Display {
    let (seed, rest) = input.split_once('\n').unwrap();
    let (start, len) = rest.split_once('\n').unwrap();
    let seed = &seed[6..];
    let start = p::<usize>(&start[16..]);
    let len = p::<usize>(len[17..].trim());

    (start..start+len).fold("".to_string(), |acc, i| acc + char_at(seed, i))
}

pub fn part_2(input: &str) -> impl std::fmt::Display {
    let (seed, rest) = input.split_once('\n').unwrap();
    let (start, len) = rest.split_once('\n').unwrap();
    let seed = &seed[6..];
    let start = p::<usize>(&start[16..]);
    let len = p::<usize>(len[17..].trim());

    (start..start+len).fold("".to_string(), |acc, i| acc + char_at(seed, i + 100000000000000))
}

#[test]
fn test() {
    let input = "Seed: abcde
Password start: 60
Password length: 8
";
    let output = "edebcaac";
    assert_eq!(part_2(input).to_string(), output.to_string());
}
