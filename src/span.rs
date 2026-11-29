use std::cmp::Ordering;
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Span {
    pub start: usize,
    pub end: Option<usize>,
}

impl Span {
    pub fn contains(&self, value: usize) -> bool {
        if let Some(end) = self.end {
            value >= self.start && value <= end
        } else {
            value >= self.start
        }
    }
}

impl Ord for Span {
    fn cmp(&self, other: &Self) -> Ordering {
        self.start.cmp(&other.start)
    }
}

impl PartialOrd for Span {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(end) = self.end {
            if self.start == end {
                write!(f, "{}", self.start)
            } else {
                write!(f, "{}:{}", self.start, end)
            }
        } else {
            write!(f, "{}:", self.start)
        }
    }
}
