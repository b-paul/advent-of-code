use crate::helper::prelude::*;
use itertools::Itertools;
use std::collections::*;

fn solve(input: &str) -> usize {
    (1..=input.len())
        .find(|&n| {
            let mut code = vec!['?'; n];
            input.char_indices().all(|(i, c)| {
                if code[i % n] == '?' {
                    code[i % n] = c;
                }
                c == '?' || c == code[i % n]
            })
        })
        .expect("can't fail i swear")
}

pub fn part_1(input: &str) -> impl std::fmt::Display {
    input.lines().map(solve).sum::<usize>()
}

pub fn part_2(input: &str) -> impl std::fmt::Display {
    solve(&input.lines().join(""))
}

#[test]
fn test() {
    let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";
    let output = 16;
    assert_eq!(part_2(input).to_string(), output.to_string());
}
