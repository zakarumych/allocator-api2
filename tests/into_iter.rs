#![cfg(feature = "alloc")]

use allocator_api2::vec;

#[repr(align(16))]
#[derive(Debug, PartialEq)]
struct Aligned;

#[test]
fn forward_iteration_preserves_zst_alignment() {
    let mut iter = vec![Aligned, Aligned, Aligned].into_iter();
    let start = iter.as_slice().as_ptr();

    assert_eq!(iter.next(), Some(Aligned));
    assert_eq!(iter.len(), 2);
    assert_eq!(iter.as_slice().as_ptr(), start);
    assert_eq!(iter.as_mut_slice(), &mut [Aligned, Aligned]);
    // Drop the iterator with elements remaining.
}
