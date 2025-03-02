// #![forbid(unsafe_code)]
#![allow(
  dead_code,
  unused_imports,
  unused_variables,
  // unused_mut,
  // unreachable_code,
  // unused_parens,
  // unused_must_use,
  // unused_assignments,
  // unused_doc_comments
)]

mod http_server;
mod core;
mod rpc;
mod error;
mod db;

use core::Core;
use std::sync::Arc;

use color_eyre::eyre;
use tracing_error::ErrorLayer;
use tracing_subscriber::{fmt::format::FmtSpan, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, Layer, Registry};


fn setup_logger() -> eyre::Result<()> {
  let format_layer = tracing_subscriber::fmt::layer()
    .with_span_events(FmtSpan::NONE)
    .with_filter(
      EnvFilter::try_from_default_env().or_else(|_| EnvFilter::try_new("warn,amadou_server=info")).expect("Failed to create EnvFilter")
    );
  
  let subscriber = Registry::default()
    .with(ErrorLayer::default())
    .with(format_layer);

  #[cfg(tokio_unstable)]
  let subscriber = subscriber.with(console_subscriber::spawn());
  
  subscriber.init();

  // set up a panic hook that logs panics to the tracing subscriber
  std::panic::set_hook(Box::new(tracing_panic::panic_hook));

  // NOTE: adds this hook instead of replacing the current one
  // let prev_hook = std::panic::take_hook();
  // std::panic::set_hook(Box::new(move |panic_info| {
  //   tracing_panic::panic_hook(panic_info);
  //   prev_hook(panic_info);
  // }));

  Ok(())
}

fn main() -> eyre::Result<()> {
  color_eyre::install()?;
  setup_logger()?;


  let core = Arc::new(Core::new()?);

  tokio::runtime::Builder::new_multi_thread()
    .enable_all()
    .build()
    .unwrap()
    .block_on(async {
      http_server::http_server(core, 8080).await
    })?;

  Ok(())
}


