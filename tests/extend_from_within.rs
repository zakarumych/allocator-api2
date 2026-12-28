#![cfg(feature = "alloc")]
#![forbid(unsafe_code)]

use allocator_api2::vec::Vec;
use std::cell::Cell;
use std::ops::{Bound, RangeBounds};

struct ChangingValidBounds {
    start_read: Cell<bool>,
    end_read: Cell<bool>,
    first_start: usize,
    later_start: usize,
    first_end: usize,
    later_end: usize,
}

impl RangeBounds<usize> for ChangingValidBounds {
    fn start_bound(&self) -> Bound<&usize> {
        if self.start_read.replace(true) {
            Bound::Included(&self.later_start)
        } else {
            Bound::Included(&self.first_start)
        }
    }

    fn end_bound(&self) -> Bound<&usize> {
        if self.end_read.replace(true) {
            Bound::Excluded(&self.later_end)
        } else {
            Bound::Excluded(&self.first_end)
        }
    }
}

#[test]
fn uses_the_validated_bounds_when_later_queries_would_also_be_valid() {
    let mut values = Vec::from([10u8, 20, 30]);
    let bounds = ChangingValidBounds {
        start_read: Cell::new(false),
        end_read: Cell::new(false),
        first_start: 0,
        later_start: 1,
        first_end: 2,
        later_end: 3,
    };
    values.extend_from_within(bounds);
    assert_eq!(values.as_slice(), &[10, 20, 30, 10, 20]);
}

#[test]
fn ordinary_ranges_match_the_standard_vector() {
    let cases = [
        (Bound::Unbounded, Bound::Unbounded),
        (Bound::Included(1), Bound::Unbounded),
        (Bound::Unbounded, Bound::Excluded(2)),
        (Bound::Included(1), Bound::Included(2)),
        (Bound::Excluded(0), Bound::Included(1)),
        (Bound::Included(2), Bound::Excluded(2)),
    ];
    for range in cases {
        let mut values = Vec::from([10u8, 20, 30]);
        let mut expected = std::vec![10u8, 20, 30];
        values.extend_from_within(range);
        expected.extend_from_within(range);
        assert_eq!(values.as_slice(), expected.as_slice());
    }
}

#[test]
fn cloned_strings_remain_independently_owned() {
    let mut values = Vec::from([String::from("a"), String::from("bc"), String::from("d")]);
    values.extend_from_within(..=1);
    assert_eq!(values.as_slice(), &["a", "bc", "d", "a", "bc"]);
    values[3].push('x');
    assert_eq!(values[0], "a");
    assert_eq!(values[3], "ax");
}
