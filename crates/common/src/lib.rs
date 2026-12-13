#![cfg_attr(
  not(test),
  deny(
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::dbg_macro,
    clippy::panic_in_result_fn
  )
)]

// #![feature(generic_const_exprs)]
// #![feature(never_type)]
// #![feature(variant_count)]
pub mod api;
pub mod constants;
pub mod crypto;
pub mod newtypes;
pub mod opaque;
// pub mod session_token;
