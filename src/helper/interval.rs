//! Interval helpers!
use std::ops::{Add, AddAssign, Sub, SubAssign};

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Interval<T: Ord> {
    All,
    To(T),
    From(T),
    Bound(T, T),
}

impl<T: Ord> Interval<T> {
    pub fn meet(self, other: Self) -> Self {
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

    pub fn contains(&self, val: &T) -> bool {
        match self {
            Interval::All => true,
            Interval::To(a) => val <= a,
            Interval::From(a) => a <= val,
            Interval::Bound(a, b) => a <= val && val <= b,
        }
    }

    pub fn is_empty(&self) -> bool {
        match self {
            Interval::Bound(a, b) => b < a,
            _ => false,
        }
    }
}

impl<T: Ord + Clone> Interval<T> {
    pub fn singleton(x: T) -> Interval<T> {
        Interval::Bound(x.clone(), x)
    }
}

impl<T: Ord + Add<Output = T>> Add for Interval<T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        match (self, rhs) {
            (Interval::All, _) | (_, Interval::All) => Interval::All,
            (Interval::To(_), Interval::From(_)) | (Interval::From(_), Interval::To(_)) => {
                Interval::All
            }
            (Interval::To(a), Interval::To(b))
            | (Interval::To(a), Interval::Bound(_, b))
            | (Interval::Bound(_, b), Interval::To(a)) => Interval::To(a + b),
            (Interval::From(a), Interval::From(b))
            | (Interval::From(a), Interval::Bound(b, _))
            | (Interval::Bound(b, _), Interval::From(a)) => Interval::From(a + b),
            (Interval::Bound(a, b), Interval::Bound(c, d)) => Interval::Bound(a + c, b + d),
        }
    }
}

impl<T: Ord + Add<Output = T> + Clone> AddAssign for Interval<T> {
    fn add_assign(&mut self, rhs: Self) {
        *self = self.clone() + rhs;
    }
}

impl<T: Ord + Sub<Output = T>> Sub for Interval<T> {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        match (self, rhs) {
            (Interval::All, _)
            | (_, Interval::All)
            | (Interval::To(_), Interval::To(_))
            | (Interval::From(_), Interval::From(_)) => Interval::All,
            (Interval::To(a), Interval::From(b))
            | (Interval::To(a), Interval::Bound(b, _))
            | (Interval::Bound(_, a), Interval::From(b)) => Interval::To(a - b),
            (Interval::From(a), Interval::To(b))
            | (Interval::From(a), Interval::Bound(_, b))
            | (Interval::Bound(a, _), Interval::To(b)) => Interval::From(a - b),
            (Interval::Bound(a, b), Interval::Bound(c, d)) => Interval::Bound(a - d, b - c),
        }
    }
}

impl<T: Ord + Sub<Output = T> + Clone> SubAssign for Interval<T> {
    fn sub_assign(&mut self, rhs: Self) {
        *self = self.clone() - rhs;
    }
}
