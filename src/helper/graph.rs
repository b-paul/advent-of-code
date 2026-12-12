use itertools::Itertools;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::fs::File;
use std::hash::Hash;
use std::io::Write;
use std::path::Path;

/// A type with read only local directed graph structure, where we don't necessarily get a way to
/// find all vertices, but we can compute adjacency.
pub trait DigraphView<V, E> {
    fn adj(&self, point: V) -> Option<impl Iterator<Item = (E, V)>>;

    /// Get the out degree of a vertex.
    fn deg(&self, point: V) -> usize {
        self.adj(point).map_or(0, |i| i.count())
    }

    /// Get the distance between two vertices given a weighting on the edges using a*, with a
    /// specified heuristic.
    fn dist_astar<F, G>(&self, source: V, target: V, weight: F, heuristic: G) -> Option<usize>
    where
        V: Clone + Ord + Hash,
        E: Clone,
        F: Fn(E) -> usize,
        G: Fn(V) -> usize,
    {
        let mut dists = HashMap::new();
        let mut pq = BinaryHeap::new();
        let mut visited = HashSet::new();

        dists.insert(source.clone(), 0);
        pq.push((Reverse(0), 0, source.clone()));

        while let Some((_, d, v)) = pq.pop() {
            if visited.contains(&v) {
                continue;
            }
            if v == target {
                break;
            }
            visited.insert(v.clone());
            for (e, v2) in self.adj(v.clone()).into_iter().flatten() {
                let d2 = d + weight(e.clone());
                if dists.get(&v2).is_none_or(|&d3| d2 < d3) {
                    pq.push((Reverse(d2 + heuristic(v2.clone())), d2, v2.clone()));
                    dists.insert(v2.clone(), d2);
                }
            }
        }

        dists.get(&target).copied()
    }

    /// Get the distance between two vertices given a weighting on the edges
    fn dist<F>(&self, source: V, target: V, weight: F) -> Option<usize>
    where
        V: Clone + Ord + Hash,
        E: Clone,
        F: Fn(E) -> usize,
    {
        self.dist_astar(source, target, weight, |_| 0)
    }

    /// Runs Dijkstra's algorithm on a set of source vertices, i.e. returns the shortest path from
    /// each vertex to any point in the set of source vertices, given a weighting function. Returns
    /// both a distance map and a back-edge map.
    fn dijkstra_set<F>(&self, sources: &[V], weight: F) -> (HashMap<V, usize>, HashMap<V, (E, V)>)
    where
        V: Clone + Ord + Hash,
        E: Clone,
        F: Fn(E) -> usize,
    {
        let mut dists = HashMap::new();
        let mut back_edges = HashMap::new();
        let mut pq = BinaryHeap::new();
        let mut visited = HashSet::new();

        for source in sources {
            dists.insert(source.clone(), 0);
            pq.push((Reverse(0), source.clone()));
        }

        while let Some((Reverse(d), v)) = pq.pop() {
            if visited.contains(&v) {
                continue;
            }
            visited.insert(v.clone());
            for (e, v2) in self.adj(v.clone()).into_iter().flatten() {
                let d2 = d + weight(e.clone());
                if dists.get(&v2).is_none_or(|&d3| d2 < d3) {
                    pq.push((Reverse(d2), v2.clone()));
                    dists.insert(v2.clone(), d2);
                    back_edges.insert(v2, (e, v.clone()));
                }
            }
        }

        (dists, back_edges)
    }

    /// Runs Dijkstra's algorithm from a source vertex, given a weighting function. Returns both a
    /// distance map and a back-edge map.
    fn dijkstra<F>(&self, source: V, weight: F) -> (HashMap<V, usize>, HashMap<V, (E, V)>)
    where
        V: Clone + Ord + Hash,
        E: Clone,
        F: Fn(E) -> usize,
    {
        self.dijkstra_set(&[source], weight)
    }

    /// Creates a new graph where trivial edges are collapsed (think o-o-o-o turning into o-o) and
    /// structure is encoded in a new edge type.
    fn collapse_with<E2, F1, F2>(&self, start: V, convert: F1, join: F2) -> EdgeMap<V, E2>
    where
        V: Copy + Eq + Hash,
        F1: Fn(E) -> E2,
        F2: Fn(E2, E2) -> E2,
    {
        let mut map = HashMap::new();
        map.insert(start, Vec::new());

        // BUG this algorithm collapses edges when they have trivial out edge relations, but does
        // not respect when edges have non-trivial edge in relations!

        let mut stack = Vec::new();
        let mut visited = HashSet::new();
        stack.push(start);
        visited.insert(start);

        while let Some(from) = stack.pop() {
            for (e, mut to) in self.adj(from).into_iter().flatten() {
                let mut prev = from;
                let mut e = convert(e);
                while let Some((e2, to2)) = self
                    .adj(to)
                    .and_then(|adjs| adjs.filter(|&(_, v)| v != prev).exactly_one().ok())
                {
                    prev = to;
                    to = to2;
                    e = join(e, convert(e2));
                }
                map.entry(from).or_default().push((e, to));
                if !visited.contains(&to) {
                    stack.push(to);
                    visited.insert(to);
                }
            }
        }

        EdgeMap { map }
    }

    /// Collapse trivial edges in a graph (o-o-o into o-o) and count how many edges are collapsed.
    fn collapse_count(&self, start: V) -> EdgeMap<V, usize>
    where
        V: Copy + Eq + Hash,
    {
        self.collapse_with(start, |_| 1, |a, b| a + b)
    }

    fn write_graphviz<P: AsRef<Path>>(
        &self,
        basepoints: impl Iterator<Item = V>,
        path: P,
    ) -> std::io::Result<()>
    where
        V: Copy + Eq + Hash + std::fmt::Debug,
        E: std::fmt::Debug,
    {
        let mut stack: Vec<_> = basepoints.collect();
        let mut vertices: HashSet<_> = stack.clone().into_iter().collect();

        while let Some(next) = stack.pop() {
            vertices.insert(next);
            for (_, adj) in self.adj(next).into_iter().flatten() {
                if !vertices.contains(&adj) {
                    stack.push(adj);
                    vertices.insert(next);
                }
            }
        }

        let mut f = File::create(path)?;

        writeln!(&mut f, "digraph {{")?;
        for v in vertices {
            for (e, v2) in self.adj(v).into_iter().flatten() {
                writeln!(&mut f, "\"{v:?}\" -> \"{v2:?}\"[label={e:?}]")?;
            }
        }
        writeln!(&mut f, "}}")?;

        Ok(())
    }

    fn write_graphviz_undirected<P: AsRef<Path>>(
        &self,
        basepoints: impl Iterator<Item = V>,
        path: P,
    ) -> std::io::Result<()>
    where
        V: Copy + Eq + Hash + std::fmt::Display,
        E: std::fmt::Debug,
    {
        let mut stack: Vec<_> = basepoints.collect();
        let mut vertices: HashSet<_> = stack.clone().into_iter().collect();

        while let Some(next) = stack.pop() {
            vertices.insert(next);
            for (_, adj) in self.adj(next).into_iter().flatten() {
                if !vertices.contains(&adj) {
                    stack.push(adj);
                    vertices.insert(next);
                }
            }
        }

        let mut f = File::create(path)?;

        writeln!(&mut f, "graph {{")?;
        let mut drawn = HashSet::new();
        for v in vertices {
            for (e, v2) in self.adj(v).into_iter().flatten() {
                if !drawn.contains(&(v2, v)) {
                    drawn.insert((v, v2));
                    writeln!(&mut f, "\"{v}\" -- \"{v2}\"[label={e:?}]")?;
                }
            }
        }
        writeln!(&mut f, "}}")?;

        Ok(())
    }
}

pub struct EdgeMap<V, E> {
    pub map: HashMap<V, Vec<(E, V)>>,
}

impl<V, E> DigraphView<V, E> for EdgeMap<V, E>
where
    V: Hash + Eq + Clone,
    E: Clone,
{
    fn adj(&self, point: V) -> Option<impl Iterator<Item = (E, V)>> {
        self.map.get(&point).map(|v| v.iter().cloned())
    }
}

impl<V, E> EdgeMap<V, E>
where
    V: Hash + Eq + Clone,
    E: Clone,
{
    /// Lists all vertices in the graph.
    pub fn verts(&self) -> impl Iterator<Item = &V> {
        self.map.keys()
    }
}

impl<V> EdgeMap<V, ()>
where
    V: Hash + Eq + Clone,
{
    /// Takes a map of undirected edges gives a graph
    pub fn of_undirected(inp: HashMap<V, Vec<V>>) -> EdgeMap<V, ()> {
        let mut map = HashMap::new();
        for (v, v2s) in inp.iter() {
            for v2 in v2s {
                map.entry(v.clone())
                    .or_insert(Vec::new())
                    .push(((), v2.clone()));
                map.entry(v2.clone())
                    .or_insert(Vec::new())
                    .push(((), v.clone()));
            }
        }
        EdgeMap { map }
    }
}

/*
pub struct ProductDigraphView<G> {
    graph: G,
}

impl<V, E, G: DigraphView<V, E>> DigraphView<Vec<V>, Vec<E>> for ProductDigraphView<G>
where
    V: Clone,
    E: Clone,
{
    fn adj(&self, point: Vec<V>) -> Option<impl Iterator<Item = (Vec<E>, Vec<V>)>> {
        let adjs = point.iter().map(|p| self.graph.adj(p.clone())).collect_vec();
        Some(
            adjs.into_iter()
                .multi_cartesian_product()
                .map(|v| {
                    (
                        v.clone().into_iter().map(|(e, _)| e).collect(),
                        v.clone().into_iter().map(|(_, v)| v).collect(),
                    )
                }),
        )
    }
}
*/
