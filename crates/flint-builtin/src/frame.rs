use core::arch::naked_asm;

#[must_use]
#[unsafe(naked)]
pub extern "C" fn frame_address<const LEVEL: usize>() -> *mut u8 {
    naked_asm!(
        "push rbp",

        "mov rbp, rsp",
        "mov rax, rbp",
        
        ".rept {level}",
        "mov rax, [rax]",
        ".endr",

        "pop rbp",
        "ret",
        level = const LEVEL,
    )
}

