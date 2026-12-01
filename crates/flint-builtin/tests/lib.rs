use core::ffi::c_void;

#[test]
fn eq_with_c() {
    unsafe extern "C" {
        safe fn helper__frame_address_zero() -> *mut c_void;
        safe fn helper__frame_address_three() -> *mut c_void;
        safe fn helper__frame_address_five() -> *mut c_void;
    }
    
    let my_ptr = flint_builtin::frame_address::<0>();
    let orig_ptr = helper__frame_address_zero().cast();
    assert_eq!(my_ptr, orig_ptr);

    let my_ptr = flint_builtin::frame_address::<3>();
    let orig_ptr = helper__frame_address_three().cast();
    assert_eq!(my_ptr, orig_ptr);

    let my_ptr = flint_builtin::frame_address::<5>();
    let orig_ptr = helper__frame_address_five().cast();
    assert_eq!(my_ptr, orig_ptr);
}