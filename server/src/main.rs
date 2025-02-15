#![forbid(unsafe_code)]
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

use core::Core;
use std::sync::Arc;

use color_eyre::eyre;
use tracing_error::ErrorLayer;
use tracing_subscriber::{fmt::format::FmtSpan, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, Layer, Registry};


fn setup_logger() -> eyre::Result<()> {
  let format_layer = tracing_subscriber::fmt::layer()
    .with_span_events(FmtSpan::NONE)
    .with_filter(
      EnvFilter::from_default_env()
        .add_directive("trace".parse()?)
    );
  
  let r = Registry::default()
    .with(ErrorLayer::default())
    .with(format_layer);

  #[cfg(tokio_unstable)]
  let r = r.with(console_subscriber::spawn());
  
  r.init();
  Ok(())
}

fn main() -> eyre::Result<()> {
  color_eyre::install()?;
  setup_logger()?;


  let core = Arc::new(Core);

  tokio::runtime::Builder::new_multi_thread()
    .enable_all()
    .build()
    .unwrap()
    .block_on(async {
      http_server::http_server(core.clone(), 8080).await
    })?;

  Ok(())
}


