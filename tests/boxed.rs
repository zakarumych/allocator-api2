#![cfg(feature = "alloc")]

use allocator_api2::{
    alloc::{AllocError, Allocator, Layout},
    boxed::Box,
};
use core::ptr::NonNull;

struct NoAlloc;

// SAFETY: This allocator never hands out a memory block.
unsafe impl Allocator for NoAlloc {
    fn allocate(&self, _: Layout) -> Result<NonNull<[u8]>, AllocError> {
        panic!("unexpected allocation")
    }

    unsafe fn deallocate(&self, _: NonNull<u8>, _: Layout) {
        panic!("unexpected deallocation")
    }
}

#[test]
fn zero_sized_boxes_skip_the_allocator() {
    drop(Box::new_in((), NoAlloc));
    Box::into_inner(Box::new_in((), NoAlloc));
    drop(Box::<[u8], _>::new_uninit_slice_in(0, NoAlloc));
    drop(Box::<[()], _>::new_uninit_slice_in(4, NoAlloc));
}
