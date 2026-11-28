use std::cmp::{Ord, Ordering};
use std::ops::{Bound, RangeBounds};

#[derive(Clone, Debug)]
pub struct ERange<T>(pub (Bound<T>, Bound<T>))
where
    T: Ord;

impl<T: Ord> PartialOrd for ERange<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T: Ord> PartialEq for ERange<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<T: Ord> Eq for ERange<T> {}

fn cmp_start<T: Ord>(a: &Bound<T>, b: &Bound<T>) -> Ordering {
    use Bound::*;
    match (a, b) {
        (Unbounded, Unbounded) => Ordering::Equal,
        (Unbounded, _) => Ordering::Less,
        (_, Unbounded) => Ordering::Greater,
        (Included(x), Included(y)) | (Excluded(x), Excluded(y)) => x.cmp(y),
        (Included(x), Excluded(y)) => x.cmp(y).then(Ordering::Less),
        (Excluded(x), Included(y)) => x.cmp(y).then(Ordering::Greater),
    }
}

impl<T> Ord for ERange<T>
where
    T: Ord,
{
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self.0 .0 == Bound::Unbounded {
            Ordering::Less
        } else if other.0 .0 == Bound::Unbounded {
            Ordering::Greater
        } else {
            cmp_start(&self.0 .0, &other.0 .0)
        }
    }
}

impl<T> ERange<T>
where
    T: Ord,
{
    pub fn new(start: Bound<T>, end: Bound<T>) -> Self {
        ERange((start, end))
    }

    pub fn contains(&self, t: &T) -> bool {
        self.0.contains(t)
    }
}
