use crate::helper::prelude::*;
use itertools::Itertools;
use std::collections::*;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Op {
    // x = x + c
    Add(i64),
    // x = c - x
    Sub(i64),
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Cond {
    A,
    Lt(i64),
    Gt(i64),
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Instr {
    op: Op,
    cond: Cond,
}

impl std::str::FromStr for Instr {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let ws = s.split_whitespace().collect_vec();
        let op = match ws[3] {
            "+" => Op::Add(p::<i64>(ws[4])),
            "-" => Op::Sub(p::<i64>(ws[2])),
            _ => Err("invalid op".to_string())?,
        };
        let cond = if ws.len() < 6 {
            Cond::A
        } else {
            match ws[7] {
                "<" => Cond::Lt(p::<i64>(ws[8])),
                ">" => Cond::Gt(p::<i64>(ws[8])),
                _ => Err("invalid cond".to_string())?,
            }
        };
        Ok(Instr { op, cond })
    }
}

pub fn part_1(input: &str) -> impl std::fmt::Display {
    input
        .lines()
        .map(|l| l.parse::<Instr>().unwrap())
        .fold(2026, |n, instr| {
            if match instr.cond {
                Cond::A => true,
                Cond::Lt(c) => n < c,
                Cond::Gt(c) => n > c,
            } {
                match instr.op {
                    Op::Add(k) => n + k,
                    Op::Sub(k) => k - n,
                }
            } else {
                n
            }
        })
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Interval {
    All,
    To(i64),
    From(i64),
    Bound(i64, i64),
}

impl Interval {
    fn meet(self, other: Self) -> Self {
        match (self, other) {
            (Interval::All, a) | (a, Interval::All) => a,
            (Interval::To(a), Interval::To(b)) => Interval::To(a.min(b)),
            (Interval::From(a), Interval::From(b)) => Interval::From(a.max(b)),
            (Interval::To(a), Interval::From(b)) | (Interval::From(b), Interval::To(a)) => {
                Interval::Bound(b, a)
            }
            (Interval::To(a), Interval::Bound(b, c)) | (Interval::Bound(b, c), Interval::To(a)) => {
                Interval::Bound(b, a.min(c))
            }
            (Interval::From(a), Interval::Bound(b, c))
            | (Interval::Bound(b, c), Interval::From(a)) => Interval::Bound(a.max(b), c),
            (Interval::Bound(a, b), Interval::Bound(c, d)) => Interval::Bound(a.max(c), b.min(d)),
        }
    }

    fn add(self, val: i64) -> Self {
        match self {
            Interval::All => Interval::All,
            Interval::To(a) => Interval::To(a + val),
            Interval::From(a) => Interval::From(a + val),
            Interval::Bound(a, b) => Interval::Bound(a + val, b + val),
        }
    }

    fn sub(self, val: i64) -> Self {
        match self {
            Interval::All => Interval::All,
            Interval::To(a) => Interval::From(val - a),
            Interval::From(a) => Interval::To(val - a),
            Interval::Bound(a, b) => Interval::Bound(val - b, val - a),
        }
    }

    fn exec(self, op: Op) -> Self {
        match op {
            Op::Add(a) => self.add(a),
            Op::Sub(a) => self.sub(a),
        }
    }

    fn contains(self, val: i64) -> bool {
        match self {
            Interval::All => true,
            Interval::To(a) => val <= a,
            Interval::From(a) => a <= val,
            Interval::Bound(a, b) => a <= val && val <= b,
        }
    }

    fn is_empty(self) -> bool {
        match self {
            Interval::Bound(a, b) => b < a,
            _ => false,
        }
    }
}

impl Op {
    fn inv(self, num: i64) -> i64 {
        match self {
            // y = x + a -> x = y - a
            Op::Add(a) => num - a,
            // y = a - x -> x = a - y
            Op::Sub(a) => a - num,
        }
    }
}

/// Get all points that evaluate to 2026 executing instructions `idx` onwards
fn points(instrs: &[Instr], idx: usize) -> Vec<i64> {
    if idx == instrs.len() {
        return vec![2026];
    }
    let i = instrs[idx];
    let points = points(instrs, idx + 1);

    match i.cond {
        Cond::A => points.into_iter().map(|n| i.op.inv(n)).collect(),
        Cond::Lt(b) => points
            .iter()
            .copied()
            .filter(|&n| n >= b)
            .chain(
                points
                    .iter()
                    .copied()
                    .map(|n| i.op.inv(n))
                    .filter(|&n| n < b),
            )
            .collect(),
        Cond::Gt(b) => points
            .iter()
            .copied()
            .filter(|&n| n <= b)
            .chain(
                points
                    .iter()
                    .copied()
                    .map(|n| i.op.inv(n))
                    .filter(|&n| n > b),
            )
            .collect(),
    }
}

fn count(instrs: &[Instr], idx: usize, stop: usize, points: &[i64], interval: Interval) -> usize {
    if interval.is_empty() {
        0
    } else if idx == stop {
        match interval {
            Interval::All => points.len(),
            Interval::To(b) => points.partition_point(|&n| n <= b),
            Interval::From(a) => points.len() - points.partition_point(|&n| a > n),
            Interval::Bound(a, b) => {
                points.partition_point(|&n| n <= b) - points.partition_point(|&n| a > n)
            }
        }
    } else {
        let i = instrs[idx];
        match i.cond {
            Cond::A => count(instrs, idx + 1, stop, points, interval.exec(i.op)),
            Cond::Lt(b) => {
                count(
                    instrs,
                    idx + 1,
                    stop,
                    points,
                    interval.meet(Interval::To(b - 1)).exec(i.op),
                ) + count(
                    instrs,
                    idx + 1,
                    stop,
                    points,
                    interval.meet(Interval::From(b)),
                )
            }
            Cond::Gt(b) => {
                count(
                    instrs,
                    idx + 1,
                    stop,
                    points,
                    interval.meet(Interval::From(b + 1)).exec(i.op),
                ) + count(
                    instrs,
                    idx + 1,
                    stop,
                    points,
                    interval.meet(Interval::To(b)),
                )
            }
        }
    }
}

pub fn part_2(input: &str) -> impl std::fmt::Display {
    let instrs = input
        .lines()
        .map(|l| l.parse::<Instr>().unwrap())
        .collect_vec();

    let mid = instrs.len() / 2;

    let mut points = points(&instrs, mid);
    points.sort();

    count(&instrs, 0, mid, &points, Interval::All)
}

#[test]
fn test() {
    let input = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";
    let output = 40;
    assert_eq!(part_2(input).to_string(), output.to_string());
}
