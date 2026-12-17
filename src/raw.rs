/// # Safety
///
/// `data` points to `len` readable values of `T` that outlive `'a`, or `len` is 0.
pub(crate) unsafe fn slice<'a, T>(data: *const T, len: usize) -> &'a [T] {
    if len == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(data, len) }
    }
}

/// # Safety
///
/// `data` points to `len` writable values of `T` that outlive `'a` and nothing else
/// aliases, or `len` is 0.
pub(crate) unsafe fn slice_mut<'a, T>(data: *mut T, len: usize) -> &'a mut [T] {
    if len == 0 {
        &mut []
    } else {
        unsafe { std::slice::from_raw_parts_mut(data, len) }
    }
}

#[test]
fn an_empty_slice_needs_no_data() {
    assert!(unsafe { slice::<u8>(std::ptr::null(), 0) }.is_empty());
    assert!(unsafe { slice_mut::<u8>(std::ptr::null_mut(), 0) }.is_empty());
}
