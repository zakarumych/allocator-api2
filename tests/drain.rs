#![cfg(feature = "alloc")]

use allocator_api2::vec;
use core::{
    cell::Cell,
    ops::{Bound, RangeBounds},
};

#[derive(Default)]
struct Bounds {
    start_calls: Cell<usize>,
    end_calls: Cell<usize>,
}

impl RangeBounds<usize> for &Bounds {
    fn start_bound(&self) -> Bound<&usize> {
        self.start_calls.set(self.start_calls.get() + 1);
        Bound::Excluded(&0)
    }

    fn end_bound(&self) -> Bound<&usize> {
        self.end_calls.set(self.end_calls.get() + 1);
        Bound::Included(&2)
    }
}

#[test]
fn drain_reads_each_bound_once() {
    let bounds = Bounds::default();
    let mut values = vec![0, 1, 2, 3];
    assert!(values.drain(&bounds).eq([1, 2]));
    assert_eq!(values.as_slice(), &[0, 3]);
    assert_eq!(bounds.start_calls.get(), 1);
    assert_eq!(bounds.end_calls.get(), 1);
}
