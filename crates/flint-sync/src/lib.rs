#![cfg_attr(not(test), no_std)]

mod oncelock;
pub use oncelock::OnceLock;
