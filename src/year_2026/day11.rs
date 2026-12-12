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

impl Op {
    fn inv(self, num: i64) -> i64 {
        match self {
            // y = x + a -> x = y - a
            Op::Add(a) => num - a,
            // y = a - x -> x = a - y
            Op::Sub(a) => a - num,
        }
    }

    fn exec_i(self, interval: Interval<i64>) -> Interval<i64> {
        match self {
            Op::Add(a) => interval + Interval::singleton(a),
            Op::Sub(a) => Interval::singleton(a) - interval,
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

fn count(
    instrs: &[Instr],
    idx: usize,
    stop: usize,
    points: &[i64],
    interval: Interval<i64>,
) -> usize {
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
            Cond::A => count(instrs, idx + 1, stop, points, i.op.exec_i(interval)),
            Cond::Lt(b) => {
                count(
                    instrs,
                    idx + 1,
                    stop,
                    points,
                    i.op.exec_i(interval.meet(Interval::To(b - 1))),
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
                    i.op.exec_i(interval.meet(Interval::From(b + 1))),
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
