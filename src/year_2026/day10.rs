use crate::helper::prelude::*;
use itertools::Itertools;
use std::collections::*;

pub fn part_1(input: &str) -> impl std::fmt::Display {
    input
        .split("\n\n")
        .map(|g| {
            let g = g.parse::<Grid<char>>().unwrap();
            let graph = g.graph_view_4(|_, _, to| to != '#');
            let sources = g
                .iter_idx()
                .filter_map(|(p, &c)| (c == 'S').then_some(p))
                .collect_vec();
            let (dists, _) = graph.dijkstra_set(&sources, |_| 1);

            g.iter_idx()
                .filter(|&(_, &c)| c == '@')
                .map(|(p, _)| dists[&p])
                .sum::<usize>()
        })
        .product::<usize>()
}

struct ProductView<'a, D: Direction, T, A>
where
    A: Fn(D, T, T) -> bool,
{
    grid: &'a Grid<T>,
    is_adj: A,
    _phantom: std::marker::PhantomData<D>,
}

impl<'a, D: Direction, T, A> DigraphView<Vec<Point>, D> for ProductView<'a, D, T, A>
where
    T: Copy,
    A: Fn(D, T, T) -> bool,
{
    fn adj(&self, points: Vec<Point>) -> Option<impl Iterator<Item = (D, Vec<Point>)>> {
        points
            .into_iter()
            .map(|p| self.grid.point(p))
            .collect::<Option<Vec<_>>>()
            .map(|v| {
                D::dir_list().into_iter().map(move |d| {
                    (
                        d,
                        v.iter()
                            .map(|p| {
                                p.move_dir(d)
                                    .and_then(|p2| {
                                        (self.is_adj)(d, *p.val(), *p2.val()).then_some(p2.pos())
                                    })
                                    .unwrap_or(p.pos())
                            })
                            .collect_vec(),
                    )
                })
            })
    }
}

pub fn part_2(input: &str) -> impl std::fmt::Display {
    input
        .split("\n\n")
        .map(|g| {
            let g = g.parse::<Grid<char>>().unwrap();

            // part 1 result for a* heuristic
            let graph = g.graph_view_4(|_, _, to| to != '#');
            let sources = g
                .iter_idx()
                .filter_map(|(p, &c)| (c == 'S').then_some(p))
                .collect_vec();
            let (base_dists, _) = graph.dijkstra_set(&sources, |_| 1);

            // now work with the product graph
            let graph = ProductView {
                grid: &g,
                is_adj: (|_: Direction4, _, to| to != '#'),
                _phantom: std::marker::PhantomData,
            };
            let robots = g
                .iter_idx()
                .filter(|&(_, &c)| c == '@')
                .map(|(p, _)| p)
                .collect_vec();
            let sources = g
                .iter_idx()
                .filter(|&(_, &c)| c == 'S')
                .map(|(p, _)| p)
                .collect_vec();
            graph
                .dist_astar(
                    robots,
                    sources,
                    |_| 1,
                    |vs| vs.into_iter().map(|r| base_dists[&r]).max().unwrap(),
                )
                .unwrap()
        })
        .product::<usize>()
}

#[test]
fn test() {
    let input = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";
    let output = 21 * 16 * 34;
    assert_eq!(part_2(input).to_string(), output.to_string());
}
