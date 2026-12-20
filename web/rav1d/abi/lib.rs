//! Integer types and errno values used by rav1d, per Emscripten's wasi/api.h.
#![no_std]
#![allow(non_camel_case_types)]
pub type ptrdiff_t = isize;
pub type intptr_t = isize;
pub type uintptr_t = usize;
pub type off_t = i64;
pub const EAGAIN: i32 = 6;
pub const EINVAL: i32 = 28;
pub const ENOENT: i32 = 44;
pub const ENOMEM: i32 = 48;
pub const ENOPROTOOPT: i32 = 50;
pub const ERANGE: i32 = 68;
