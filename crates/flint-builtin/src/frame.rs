use core::arch::naked_asm;

#[allow(
    clippy::doc_markdown,
    reason = "clippy gives bad suggestions on how to format md"
)]
#[doc = include_str!("../docs/frame_address.md")]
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

