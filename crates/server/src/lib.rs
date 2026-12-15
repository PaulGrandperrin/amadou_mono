// #![forbid(unsafe_code)]
#![expect(dead_code, reason = "WIP server APIs not yet wired end-to-end")]
#![deny(unused_must_use)]
#![cfg_attr(
  not(test),
  deny(
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::dbg_macro,
    clippy::panic_in_result_fn
  )
)]

use color_eyre::eyre;
use tracing_error::ErrorLayer;
use tracing_subscriber::{
  fmt::format::FmtSpan, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, Layer, Registry,
};

pub mod core;
pub mod crypto;
pub mod error;
pub mod http_server;
pub mod persistence;
pub mod rpc;
pub mod session_token;

pub fn setup_logger() -> eyre::Result<()> {
  #[expect(
    clippy::expect_used,
    reason = "static fallback EnvFilter directive is guaranteed valid"
  )]
  let env_filter = EnvFilter::try_from_default_env()
    .or_else(|_| EnvFilter::try_new("warn,amadou_server=info,server=info,admin=info"))
    .expect("Failed to create EnvFilter");
  let format_layer = tracing_subscriber::fmt::layer()
    .with_span_events(FmtSpan::NONE)
    .with_filter(env_filter);

  let subscriber = Registry::default()
    .with(ErrorLayer::default())
    .with(format_layer);

  #[cfg(tokio_unstable)]
  let subscriber = subscriber.with(console_subscriber::spawn());

  subscriber.init();

  // set up a panic hook that logs panics to the tracing subscriber
  std::panic::set_hook(Box::new(|panic_info| {
    tracing_panic::panic_hook(panic_info);
    std::process::exit(1); // exit the process after logging the panic to make as much noise as possible
  }));

  // NOTE: adds this hook instead of replacing the current one
  // let prev_hook = std::panic::take_hook();
  // std::panic::set_hook(Box::new(move |panic_info| {
  //   tracing_panic::panic_hook(panic_info);
  //   prev_hook(panic_info);
  // }));

  Ok(())
}
