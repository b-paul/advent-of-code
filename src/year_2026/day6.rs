use crate::helper::prelude::*;
use itertools::Itertools;
use std::collections::*;

fn parse(input: &str) -> EdgeMap<&str, ()> {
    EdgeMap::of_undirected(
        input
            .lines()
            .map(|l| {
                let (f, ts) = l.split_once('-').unwrap();
                (f, ts.split(',').collect())
            })
            .collect(),
    )
}

/// Translate the graph in an adj list form into a coordinate grid.
fn gridify<'a>(g: &EdgeMap<&'a str, ()>) -> [HashMap<&'a str, usize>; 2] {
    // We choose an origin vertex to be a corner (deg=2), then get the two edges of the grid
    // adjacent to that corner. The coordinate of a vertex is then the distances to those two lines!
    let ord2s = g.verts().copied().filter(|v| g.deg(v) == 2).collect_vec();
    let origin = ord2s[0];

    let (dists, back) = g.dijkstra(origin, |_| 1);
    let corners = ord2s[1..]
        .iter()
        .copied()
        .sorted_by_key(|v| dists[v])
        .take(2)
        .collect_vec();
    let lines = corners
        .iter()
        .copied()
        .map(|v| std::iter::successors(Some(v), |v| back.get(v).map(|e| e.1)).collect_vec())
        .collect_vec();
    let mut coords = lines.iter().map(|l| g.dijkstra_set(l, |_| 1).0);

    [coords.next().unwrap(), coords.next().unwrap()]
}

pub fn part_1(input: &str) -> impl std::fmt::Display {
    let g = parse(input);
    let width = g.verts().count().isqrt();
    let [xs, ys] = gridify(&g);

    g.verts()
        .copied()
        .find(|&v| xs[v] == width / 2 && ys[v] == width / 2)
        .unwrap()
}

pub fn part_2(input: &str) -> impl std::fmt::Display {
    let g = parse(input);
    let width = g.verts().count().isqrt() as isize;
    let [xs, ys] = gridify(&g);

    // A change in orientation is precisely a square dihedral group action!
    // We can determine this action by noting every D8 element can be seen as maybe a swap of the x
    // and y axis, then maybe a flip in one axis, then maybe a flip in the other axis.
    //
    // After this we find the correct offset and we have the reparameterisation!

    let t = |v: &str| (xs[v] as isize, ys[v] as isize);
    // In the correct parameterisation, |1.x - 2.x| = 18, so if it's 20 we need to swap.
    let t = |v: &str| {
        let (x, y) = t(v);
        if t("1").0.abs_diff(t("2").0) != 18 {
            (y, x)
        } else {
            (x, y)
        }
    };
    // In the correct parameterisation, 2.x is left of 1.x
    let t = |v: &str| {
        let (x, y) = t(v);
        if t("2").0 > t("1").0 {
            (width - x, y)
        } else {
            (x, y)
        }
    };
    // In the correct parameterisation, 1.y is below of 2.y
    let t = |v: &str| {
        let (x, y) = t(v);
        if t("1").1 > t("2").1 {
            (x, width - y)
        } else {
            (x, y)
        }
    };
    // Finally we correct for offset.
    let t = |v: &str| {
        let (x, y) = t("1");
        let (dx, dy) = (47 - x, 30 - y);
        let (x, y) = t(v);
        (x + dx, y + dy)
    };
    assert_eq!(t("1"), (47, 30));
    assert_eq!(t("2"), (29, 59));
    assert_eq!(t("3"), (56, 35));

    let (x, y) = t("2026");
    x.to_string() + "," + &y.to_string()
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
    assert_eq!(part_2(input).to_string(), output.to_string());
}
