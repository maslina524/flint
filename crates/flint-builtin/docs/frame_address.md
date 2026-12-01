# `__builtin_frame_address` recreation

The function is designed to be entirely compile-time and to generate the exact same machine code as the original C/C++ intrinsic.

## C/C++ (`gcc -O1 -fno-omit-frame-pointer`)

```c
void* zero()  { return __builtin_frame_address(0); }
void* three() { return __builtin_frame_address(3); }
void* five()  { return __builtin_frame_address(5); }
```

### Godbolt ASM Result

```x86asm
zero:
        push    rbp
        mov     rbp, rsp
        mov     rax, rbp
        pop     rbp
        ret
three:
        push    rbp
        mov     rbp, rsp
        mov     rax, QWORD PTR [rbp+0]
        mov     rax, QWORD PTR [rax]
        mov     rax, QWORD PTR [rax]
        pop     rbp
        ret
five:
        push    rbp
        mov     rbp, rsp
        mov     rax, QWORD PTR [rbp+0]
        mov     rax, QWORD PTR [rax]
        mov     rax, QWORD PTR [rax]
        mov     rax, QWORD PTR [rax]
        mov     rax, QWORD PTR [rax]
        pop     rbp
        ret
```

## Rust Recreation (`rustc -C opt-level=1 -C force-frame-pointers=yes`)

```rust,norun
#[inline(always)]
unsafe fn frame_address<const LEVEL: usize>() -> *mut u8 {
    // ...
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn zero() -> *mut u8  { frame_address::<0>() }

#[unsafe(no_mangle)]
pub unsafe extern "C" fn three() -> *mut u8 { frame_address::<3>() }

#[unsafe(no_mangle)]
pub unsafe extern "C" fn five() -> *mut u8  { frame_address::<5>() }
```

### Godbolt ASM Result

```x86asm
frame_address::<0usize>:
        push    rbp
        mov     rbp, rsp
        mov     rax, rbp
        pop     rbp
        ret

frame_address::<3usize>:
        push    rbp
        mov     rbp, rsp
        mov     rax, rbp
        mov     rax, qword ptr [rax]
        mov     rax, qword ptr [rax]
        mov     rax, qword ptr [rax]
        pop     rbp
        ret

frame_address::<5usize>:
        push    rbp
        mov     rbp, rsp
        mov     rax, rbp
        mov     rax, qword ptr [rax]
        mov     rax, qword ptr [rax]
        mov     rax, qword ptr [rax]
        mov     rax, qword ptr [rax]
        mov     rax, qword ptr [rax]
        pop     rbp
        ret

five:
        push    rbp
        mov     rbp, rsp
        pop     rbp
        jmp     qword ptr [rip + frame_address::<5usize>@GOTPCREL]

three:
        push    rbp
        mov     rbp, rsp
        pop     rbp
        jmp     qword ptr [rip + frame_address::<3usize>@GOTPCREL]

zero:
        push    rbp
        mov     rbp, rsp
        pop     rbp
        jmp     qword ptr [rip + frame_address::<0usize>@GOTPCREL]
```
