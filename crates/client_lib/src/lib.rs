#![cfg_attr(
  not(test),
  deny(
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::dbg_macro,
    clippy::panic_in_result_fn
  )
)]

pub mod api_client;
pub mod api_error;
pub mod core;

pub use amadou_common_lib::*;
