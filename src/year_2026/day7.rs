use crate::helper::prelude::*;
use itertools::Itertools;
use std::collections::*;

use std::str::FromStr;

#[derive(Debug, Clone)]
enum Instruction {
    /// A = x
    At(String, Point),
    // A = B + o
    Offset(String, Offset, String),
    // A = (B+C)/2
    Between(String, String, String),
}

impl FromStr for Instruction {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut i = s.split_whitespace();
        let from = i.next().unwrap().to_string();
        i.next().unwrap();
        match i.next().unwrap() {
            "at" => {
                let p = read_point(i.next().unwrap());
                Ok(Instruction::At(from, p))
            }
            "between" => {
                let first = i.next().unwrap().to_string();
                i.next().unwrap();
                let second = i.next().unwrap().to_string();
                Ok(Instruction::Between(from, first, second))
            }
            o => {
                let o = read_offset(o);
                i.next().unwrap();
                let of = i.next().unwrap().to_string();
                Ok(Instruction::Offset(from, o, of))
            }
        }
    }
}

pub fn part_1(input: &str) -> impl std::fmt::Display {
    let mut instrs: VecDeque<_> = input
        .lines()
        .flat_map(|s| s.parse::<Instruction>())
        .collect();
    let mut poses = HashMap::new();

    while let Some(instr) = instrs.pop_front() {
        if poses.contains_key("SHOVEL") {
            break;
        }
        match instr.clone() {
            Instruction::At(a, point) => {
                poses.insert(a, point);
            }
            Instruction::Offset(a, offset, b) => {
                if let Some(b) = poses.get(&b) {
                    poses.insert(a, b.move_off(offset).unwrap());
                } else {
                    instrs.push_back(instr);
                }
            }
            Instruction::Between(a, b, c) => {
                if let Some(b) = poses.get(&b)
                    && let Some(c) = poses.get(&c)
                {
                    poses.insert(a, b.midpoint(*c).unwrap());
                } else {
                    instrs.push_back(instr);
                }
            }
        }
    }

    poses["SHOVEL"].x.to_string() + "," + &poses["SHOVEL"].y.to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Node {
    Point(Point),
    Variable(String),
    Offset(String, Offset),
    Between(String, String),
    // A = (B+C)/2
    // -> B = 2A - C = A + (A-C)
    Again(String, String),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Constr(Node, Node);

impl Instruction {
    fn constrs(&self) -> Vec<Constr> {
        match self {
            Instruction::At(a, point) => {
                vec![Constr(Node::Variable(a.clone()), Node::Point(*point))]
            }
            Instruction::Offset(a, offset, b) => {
                vec![
                    Constr(Node::Variable(a.clone()), Node::Offset(b.clone(), *offset)),
                    Constr(Node::Variable(b.clone()), Node::Offset(a.clone(), -*offset)),
                ]
            }
            Instruction::Between(a, b, c) => {
                vec![
                    Constr(Node::Variable(b.clone()), Node::Again(c.clone(), a.clone())),
                    Constr(Node::Variable(c.clone()), Node::Again(b.clone(), a.clone())),
                    Constr(
                        Node::Variable(a.clone()),
                        Node::Between(b.clone(), c.clone()),
                    ),
                    Constr(
                        Node::Between(b.clone(), c.clone()),
                        Node::Between(c.clone(), b.clone()),
                    ),
                ]
            }
        }
    }
}

fn eval(
    n: Node,
    un: &mut UnionFindSet<Node>,
    stack: &mut Vec<Node>,
    memo: &mut HashMap<Node, Option<Point>>,
) -> Option<Point> {
    if let Some(p) = memo.get(&un.find(n.clone())) {
        return *p;
    }
    if stack.iter().any(|n2| un.equiv(n.clone(), n2.clone())) {
        return None;
    }
    stack.push(n.clone());

    println!("{stack:?}");
    println!("{:?}", un.component(n.clone()));

    let ans = un
        .component(n.clone())
        .iter()
        .filter_map(|n| match n.clone() {
            Node::Point(point) => Some(point),
            Node::Variable(_) => None,
            Node::Offset(x, offset) => {
                eval(Node::Variable(x), un, stack, memo).and_then(|p| p.move_off(offset))
            }
            Node::Between(x, y) => eval(Node::Variable(x), un, stack, memo)
                .and_then(|p| eval(Node::Variable(y), un, stack, memo).and_then(|q| p.midpoint(q))),
            Node::Again(x, y) => eval(Node::Variable(x), un, stack, memo).and_then(|p| {
                eval(Node::Variable(y), un, stack, memo).and_then(|q| q.move_off(q.rel_off(p)))
            }),
        })
        .next();
    stack.pop();
    if let Some(p) = ans {
        if !memo.get(&un.find(n.clone())).is_none_or(|x| x == &ans) {
            println!("{:?} {:?} {:?}", n, memo.get(&un.find(n.clone())), ans);
        }
        assert!(memo.get(&un.find(n.clone())).is_none_or(|x| x == &ans));
        println!("!!!!! {n:?} = {p}");
        memo.insert(un.find(n.clone()), Some(p));
    }
    ans
}

pub fn part_2(input: &str) -> impl std::fmt::Display {
    let instrs = input
        .lines()
        .flat_map(|s| s.parse::<Instruction>())
        .collect_vec();

    /*
    let mut constrs = instrs
        .iter()
        .flat_map(|instr| instr.constrs())
        .collect_vec();

    let mut constrs2 = vec![];

    // a = mid(b, c) iff a + x = mid(b + x, c + x) i.e. a = mid(b+x, c+x) - x
    for Constr(a, b) in constrs.iter().cloned() {
        if let Node::Variable(a) = a
            && let Node::Between(b, h) = b
        {
            for (c, d, o) in constrs
                .iter()
                .filter_map(|Constr(c, d)| {
                    if let (Node::Variable(c), Node::Offset(d, o)) = (c, d)
                        && c == &b
                    {
                        Some((d, o))
                    } else {
                        None
                    }
                })
                .cartesian_product(constrs.iter().filter_map(|Constr(c, d)| {
                    if let (Node::Variable(c), Node::Offset(d, o)) = (c, d)
                        && c == &h
                    {
                        Some((d, o))
                    } else {
                        None
                    }
                }))
                .filter_map(|((c, o1), (d, o2))| (o1 == o2).then_some((c, d, o1)))
            {
                for Constr(e, f) in constrs.iter().cloned() {
                    if let Node::Variable(e) = e
                        && let Node::Between(f, g) = f
                        && ((&f == c
                        && &g == d) || (&f == d && &g == c))
                    {
                        constrs2.push(Constr(Node::Variable(a.clone()), Node::Offset(e, -*o)))
                    }
                }
            }
        }
    }

    println!("{constrs2:?}");

    constrs.append(&mut constrs2);

    let vars = constrs
        .iter()
        .flat_map(|Constr(n1, n2)| [n1.clone(), n2.clone()])
        .filter_map(|n| match n {
            Node::Variable(v) => Some(v),
            _ => None,
        })
        .collect_vec();

    let mut un = UnionFindSet::new(
        constrs
            .iter()
            .flat_map(|Constr(n1, n2)| [n1.clone(), n2.clone()]),
    );
    for Constr(a, b) in constrs.iter().cloned() {
        un.join(a, b);
    }

    // // a = mid(b, c) iff a + x = mid(b + x, c + x) i.e. a = mid(b+x, c+x) - x
    // for repr in un.classes().collect_vec().into_iter() {
    //     let class = un.component(repr.clone());
    //     for n in &class {
    //         match n.clone() {
    //             Node::Between(a, b) => {
    //                 let c1 = un.component(Node::Variable(a));
    //                 let c2 = un.component(Node::Variable(b));
    //                 for (n2, o) in c1
    //                     .iter()
    //                     .cartesian_product(c2.iter())
    //                     .filter_map(|(n2, n3)| {
    //                         // a = c + o, b = d + o
    //                         // -> n = mid(c, d) - o
    //                         if let Node::Offset(c, o1) = n2.clone()
    //                             && let Node::Offset(d, o2) = n3.clone()
    //                             && o1 == o2
    //                         {
    //                             let n4 = Node::Between(c.clone(), d.clone());
    //                             un.contains(&n4).then_some((n4, o1))
    //                         } else {
    //                             None
    //                         }
    //                     })
    //                     .collect_vec()
    //                     .into_iter()
    //                 {
    //                     let comp = un.component(n2);
    //                     for n in &comp {
    //                         if let Node::Variable(v) = n.clone() {
    //                             un.equiv(repr.clone(), Node::Offset(v, -o));
    //                         }
    //                     }
    //                 }
    //             }
    //             Node::Again(a, b) => {
    //                 todo!()
    //             }
    //             _ => (),
    //         }
    //     }
    // }

    /*
    let mut poses = HashMap::new();
    for instr in instrs {
        match instr {
            Instruction::At(a, point) => {
                poses
                    .entry(a)
                    .or_insert(Vec::new())
                    .push(Position::Point(point));
            }
            Instruction::Offset(a, offset, b) => {
                poses
                    .entry(a.clone())
                    .or_insert(Vec::new())
                    .push(Position::Offset(b.clone(), offset));
                poses
                    .entry(b)
                    .or_insert(Vec::new())
                    .push(Position::Offset(a, -offset));
            }
            Instruction::Between(a, b, c) => {
                poses
                    .entry(b.clone())
                    .or_insert(Vec::new())
                    .push(Position::Again(c.clone(), a.clone()));
                poses
                    .entry(c.clone())
                    .or_insert(Vec::new())
                    .push(Position::Again(b.clone(), a.clone()));
                poses
                    .entry(a)
                    .or_insert(Vec::new())
                    .push(Position::Between(b, c));
            }
        }
    }
    */

    let mut stack = vec![];
    let mut memo = HashMap::new();
    for v in vars {
        let _ = eval(Node::Variable(v), &mut un, &mut stack,&mut memo);
    }
    let p = eval(
        Node::Variable("BH".to_string()),
        &mut un,
        &mut stack,
        &mut memo,
    );
    println!("{p:?}");
    for (k, v) in memo {
        println!("{k:?} {v:?}");
    }
    //poses["X"].x.to_string() + "," + &poses["X"].y.to_string()

    /*
    let vars = instrs
        .iter()
        .flat_map(|instr| match instr {
            Instruction::At(a, _) => vec![a],
            Instruction::Offset(a, _, b) => vec![a, b],
            Instruction::Between(a, b, c) => vec![a, b, c],
        })
        .unique()
        .collect_vec();
    println!("{}", vars.len());
    */
    */

    // GRRR we CAN do this with linear algebra!! i thought of this hours ago and rejected it for
    // some reason.........
    //
    // we have many variables and many equations! this forms a system A x = b, where A is probably
    // not square. We can solve it with gaussian elimination so that L U x = b
    let vars = instrs
        .iter()
        .flat_map(|instr| match instr {
            Instruction::At(a, _) => vec![a],
            Instruction::Offset(a, _, b) => vec![a, b],
            Instruction::Between(a, b, c) => vec![a, b, c],
        })
        .unique()
        .cloned()
        .enumerate()
        .map(|(i, v)| (v, i))
        .collect::<HashMap<_, _>>();

    let mut m = vec![];
    let mut bx = vec![];
    let mut by = vec![];

    for instr in &instrs {
        let mut row = vec![0.; vars.len()];
        let (b_x, b_y) = match instr {
            Instruction::At(a, point) => {
                row[vars[a]] = 1.;
                (point.x as f64, point.y as f64)
            }
            Instruction::Offset(a, offset, b) => {
                // a = o + b -> a - b = o
                row[vars[a]] = 1.;
                row[vars[b]] = -1.;
                (offset.dx as f64, offset.dy as f64)
            }
            Instruction::Between(a, b, c) => {
                // a = b/2 + c/2 -> 2a - b - c = 0
                row[vars[a]] = 2.;
                row[vars[b]] = -1.;
                row[vars[c]] = -1.;
                (0., 0.)
            }
        };
        m.append(&mut row);
        bx.push(b_x);
        by.push(b_y);
    }

    let rows = instrs.len();
    let cols = vars.len();
    let m = nalgebra::DMatrix::from_row_iterator(rows, cols, m);
    let bx = nalgebra::DMatrix::from_iterator(rows, 1, bx);
    let by = nalgebra::DMatrix::from_iterator(rows, 1, by);
    let i = m.clone().pseudo_inverse(0.00000000000001).unwrap();
    let x = i.clone() * bx;
    let y = i * by;

    println!("{} {}", x[vars["X"]] as u64, y[vars["X"]] as u64);

    (x[vars["X"]] as u64).to_string() + "," + & (y[vars["X"]] as u64).to_string()
}

#[test]
fn test() {
    let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";
    let output = "10185,13797";
    assert_eq!(part_1(input).to_string(), output.to_string());
}
