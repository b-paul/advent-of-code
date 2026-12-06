use crate::helper::prelude::*;
use itertools::Itertools;
use std::collections::*;

pub fn part_1(input: &str) -> impl std::fmt::Display {
    let map = input.lines().map(|l| {
        let (f, ts) = l.split_once('-').unwrap();
        (f, ts.split(',').collect())
    }).collect();
    let g = EdgeMap::of_undirected(map);

    g.write_graphviz_undirected(g.verts().copied(), "graph.dot").unwrap();

    //let ord2s = g.verts().filter(|v| g.deg(v) == 2).collect_vec();

    "just look at the graphvis with -Kneato lololol"
}

pub fn part_2(_input: &str) -> impl std::fmt::Display {
    "with part 1 ans, just look at the graphvis with -Kneato lololol"
}

#[test]
fn test() {
    let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";
    let output = 6;
    assert_eq!(part_1(input).to_string(), output.to_string());
}
