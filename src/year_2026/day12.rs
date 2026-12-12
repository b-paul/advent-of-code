use crate::helper::prelude::*;
use itertools::Itertools;
use std::collections::*;

fn edge(g: &Grid<char>, dir: usize) -> Point {
    match dir {
        0 => Point {
            x: g.width() / 2,
            y: 0,
        },
        1 => Point {
            x: g.width() - 1,
            y: g.height() / 2,
        },
        2 => Point {
            x: g.width() / 2,
            y: g.height() - 1,
        },
        3 => Point {
            x: 0,
            y: g.height() / 2,
        },
        _ => unreachable!(),
    }
}

pub fn part_1(input: &str) -> impl std::fmt::Display {
    let rooms = input
        .split("\n\n\n")
        .map(|blob| {
            let mut i = blob.split("\n\n");
            let room = i.next().unwrap().chars().nth(6).unwrap();
            let recursive = i.next().unwrap().parse::<Grid<char>>().unwrap();
            let mundane = i.next().unwrap().parse::<Grid<char>>().unwrap();
            (room, (recursive, mundane))
        })
        .collect::<HashMap<_, _>>();

    // At the mundane stage, we can find distances from each edge to each other edge...
    // then how do we do the recursive step :sob:
    //
    // uhhhhh we get a graph ... vertices are the four edges of a cell
    // can travel to adjacent cells edges in 1 step, then travel within a cell in (dijkstra lookup)
    // steps....
    //
    // then we traverse this graph !! ummmm
    //
    // then in the second recursive layer .............. our vertices are ... any of the edges of
    // vertices in the first recursive layer .........
    //
    //
    // oh! a lot of these mundane rooms don't have paths!
    //
    // hdbimhbugmiw i BET you eric made it so that after recursive expansion there's still only at
    // most edges between the midpoints of the grids (this is true in the first expanded example)
    //
    // hmm this property could be validated by induction......

    let mundane_dists = rooms
        .iter()
        .map(|(c, (_, m))| {
            let graph = m.graph_view_4(|_, _, to| to != '#');
            let map: [[Option<usize>; 4]; 4] = std::array::from_fn(|from| {
                std::array::from_fn(|to| graph.dist(edge(m, from), edge(m, to), |_| 1))
            });
            (c, map)
        })
        .collect::<HashMap<_, _>>();

    let mut cur_dists = mundane_dists;

    for _ in 0..9 {
        let new_dists = rooms
            .iter()
            .map(|(c, (r, _))| {
                let map = r
                    .bounds()
                    .iter_points()
                    .flat_map(|p| Direction4::dir_list().into_iter().map(move |d| (p, d)))
                    .map(|(p, d)| {
                        (
                            (p, d),
                            Direction4::dir_list()
                                .into_iter()
                                .filter_map(|d2| {
                                    if d2 == d {
                                        p.move_dir(d)
                                            .filter(|p2| r.contains_point(*p2))
                                            .map(|p2| (1, (p2, d.opposite())))
                                    } else {
                                        cur_dists[&r[p]][d as usize][d2 as usize]
                                            .map(|n| (n, (p, d2)))
                                    }
                                })
                                .collect(),
                        )
                    })
                    .collect();
                let graph = EdgeMap { map };
                let map: [[Option<usize>; 4]; 4] = std::array::from_fn(|from| {
                    std::array::from_fn(|to| {
                        graph.dist(
                            (edge(r, from), Direction4::dir_list()[from]),
                            (edge(r, to), Direction4::dir_list()[to]),
                            |e| e,
                        )
                    })
                });
                (c, map)
            })
            .collect::<HashMap<_, _>>();

        cur_dists = new_dists;
    }

    cur_dists[&'T'][3][1].unwrap()
}

pub fn part_2(_input: &str) -> impl std::fmt::Display {
    "press the button!"
}

#[test]
fn test() {
    let input = "Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##
";
    let output = 19472200;
    assert_eq!(part_1(input).to_string(), output.to_string());
}
