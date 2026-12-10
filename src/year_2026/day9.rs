use crate::helper::prelude::*;
use itertools::Itertools;
use std::collections::*;

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Trit {
    T,
    F,
    U,
}

type Trace = [Trit; 4];

fn parse(input: &str) -> Grid<Trace> {
    input.parse::<Grid<char>>().unwrap().map(|c| {
        use Trit as T;
        match c {
            '#' => [T::F; 4],
            '|' => [T::T, T::F, T::T, T::F],
            '-' => [T::F, T::T, T::F, T::T],
            'F' => [T::F, T::T, T::T, T::F],
            '7' => [T::F, T::F, T::T, T::T],
            'L' => [T::T, T::T, T::F, T::F],
            'J' => [T::T, T::F, T::F, T::T],
            '.' => [T::U; 4],
            _ => unreachable!(),
        }
    })
}

fn infer(t: Trace) -> Option<Trace> {
    use Trit as T;
    match t {
        [T::F, T::F, T::F, T::F] => Some([T::F, T::F, T::F, T::F]),
        [T::T, _, T::T, _] | [_, T::F, _, T::F] => Some([T::T, T::F, T::T, T::F]),
        [_, T::T, _, T::T] | [T::F, _, T::F, _] => Some([T::F, T::T, T::F, T::T]),
        [_, T::T, T::T, _] | [T::F, _, _, T::F] => Some([T::F, T::T, T::T, T::F]),
        [_, _, T::T, T::T] | [T::F, T::F, _, _] => Some([T::F, T::F, T::T, T::T]),
        [T::T, T::T, _, _] | [_, _, T::F, T::F] => Some([T::T, T::T, T::F, T::F]),
        [T::T, _, _, T::T] | [_, T::F, T::F, _] => Some([T::T, T::F, T::F, T::T]),
        _ => None,
    }
}

fn calculate(g: Grid<Trace>) -> usize {
    let g = g.map(|a| {
        use Trit as T;
        match a {
            [T::F, T::F, T::F, T::F] => '#',
            [T::T, T::F, T::T, T::F] => '|',
            [T::F, T::T, T::F, T::T] => '-',
            [T::F, T::T, T::T, T::F] => 'F',
            [T::F, T::F, T::T, T::T] => '7',
            [T::T, T::T, T::F, T::F] => 'L',
            [T::T, T::F, T::F, T::T] => 'J',
            _ => '.',
        }
    });

    println!("{g}");

    g.iter_idx()
        .map(|(p, c)| {
            (match c {
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => 0,
            }) * (p.x * 1000 + p.y + 1)
        })
        .sum::<usize>()
}

pub fn part_1(input: &str) -> impl std::fmt::Display {
    let mut g = parse(input);

    while {
        let mut modified = false;

        for p in g.bounds().iter_points() {
            let t: [Trit; 4] = Direction4::dir_list()
                .into_iter()
                .map(|d| match g[p][d as usize] {
                    Trit::U => p
                        .move_dir(d)
                        .and_then(|p2| g.contains_point(p2).then(|| g[p2][d.opposite() as usize]))
                        .unwrap_or(Trit::F),
                    o => o,
                })
                .collect_vec()
                .try_into()
                .unwrap();
            let t = infer(t).unwrap_or(t);
            if t != g[p] {
                modified = true;
                g[p] = t;
            }
        }

        modified
    } {}

    calculate(g)
}

pub fn part_2(input: &str) -> impl std::fmt::Display {
    let mut g = parse(input);

    // Union find each point on the grid, two points are equivalent if they are connected.
    // We disallow connecting two points in the same component to create a cycle *unless* it's
    // creating the one cycle of the whole circuit.
    let mut un = UnionFind::new(g.bounds().iter_points().filter(|&p| g[p] != [Trit::F; 4]));
    for p in g.iter_points() {
        for d in Direction4::dir_list()
            .into_iter()
            .filter(|&d| p.val()[d as usize] == Trit::T)
        {
            if let Some(p2) = p.move_dir(d) {
                un.join(p.pos(), p2.pos());
            }
        }
    }

    while {
        let mut modified = false;

        for p in g.bounds().iter_points() {
            let t: [Trit; 4] = Direction4::dir_list()
                .into_iter()
                .map(|d| match g[p][d as usize] {
                    Trit::U => p
                        .move_dir(d)
                        .and_then(|p2| {
                            g.contains_point(p2)
                                .then(|| match g[p2][d.opposite() as usize] {
                                    Trit::U if un.len() > 1 && un.equiv(p, p2) => Trit::F,
                                    o => o,
                                })
                        })
                        .unwrap_or(Trit::F),
                    o => o,
                })
                .collect_vec()
                .try_into()
                .unwrap();

            let t = infer(t).unwrap_or(t);
            if t != g[p] {
                modified = true;
                g[p] = t;
            }

            for d in Direction4::dir_list()
                .into_iter()
                .filter(|&d| g[p][d as usize] == Trit::T)
            {
                if let Some(p2) = p.move_dir(d).filter(|&p| g.contains_point(p)) {
                    un.join(p, p2);
                }
            }
        }

        modified
    } {}

    calculate(g)
}

#[test]
fn test() {
    let input = "...#..
......
F...F.
L..7..
......
...#..
";
    let output = 662985;
    assert_eq!(part_2(input).to_string(), output.to_string());
}
