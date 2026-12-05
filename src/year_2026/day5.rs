use crate::helper::prelude::*;
use itertools::Itertools;
use std::collections::*;

use std::str::FromStr;

#[derive(Debug, Copy, Clone)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(char, char),
    Oct,
    Backspace,
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let b = s.as_bytes();
        match b[1] {
            b'0'..=b'9' => match b[2] {
                b']' => Ok(Button::Append((b[1] - b'0') as u64)),
                b'-' => Ok(Button::Replace(b[1] as char, b[4] as char)),
                _ => Err("idk".to_string()),
            },
            b'*' => Ok(Button::Multiply((b[2] - b'0') as u64)),
            b'/' => Ok(Button::Divide((b[2] - b'0') as u64)),
            b'o' => Ok(Button::Oct),
            b'b' => Ok(Button::Backspace),
            _ => Err("idk".to_string()),
        }
    }
}

impl Button {
    fn apply(&self, n: u64) -> u64 {
        match self {
            Button::Append(m) => n * 10 + m,
            Button::Multiply(m) => n * m,
            Button::Divide(m) => n / m,
            Button::Replace(f, t) => n
                .to_string()
                .replace(*f, &t.to_string())
                .parse::<u64>()
                .unwrap(),
            Button::Oct => format!("{n:o}").parse::<u64>().unwrap(),
            Button::Backspace => n / 10,
        }
    }

    fn apply2(&self, n: u64) -> u64 {
        let n2 = self.apply(n);
        if n2 > 9999 { n } else { n2 }
    }
}

pub fn part_1(input: &str) -> impl std::fmt::Display {
    let buttons = input
        .split_whitespace()
        .map(|b| b.parse::<Button>().unwrap())
        .collect_vec();

    let mut nums = HashSet::new();
    let mut stack = vec![(0, 3)];
    while let Some((n, d)) = stack.pop() {
        nums.insert(n);
        if d > 0 {
            for b in &buttons {
                stack.push((b.apply(n), d - 1));
            }
        }
    }

    nums.into_iter().sum::<u64>()
}

pub fn part_2(input: &str) -> impl std::fmt::Display {
    let buttons = input
        .split_whitespace()
        .map(|b| b.parse::<Button>().unwrap())
        .collect_vec();

    let mut nums = HashSet::new();
    let mut stack = vec![0];
    nums.insert(0);
    while let Some(n) = stack.pop() {
        for b in &buttons {
            let n2 = b.apply2(n);
            if !nums.contains(&n2) {
                stack.push(n2);
                nums.insert(n2);
            }
        }
    }

    nums.into_iter().sum::<u64>()
}

#[test]
fn test() {
    let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    let output = 35332647;
    assert_eq!(part_2(input).to_string(), output.to_string());
}
