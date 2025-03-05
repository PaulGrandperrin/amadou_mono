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
#![deny(
  unused_must_use
)]

use std::sync::Arc;

use amadou_server::{core::Core, http_server, setup_logger};
use color_eyre::eyre;
use tracing_error::ErrorLayer;
use tracing_subscriber::{fmt::format::FmtSpan, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, Layer, Registry};


fn main() -> eyre::Result<()> {
  color_eyre::install()?;
  setup_logger()?;

  tokio::runtime::Builder::new_multi_thread()
    .enable_all()
    .build()
    .unwrap()
    .block_on(async {
      let core = Arc::new(Core::new().await?);
      http_server::http_server(core, 8080).await
    })?;

  Ok(())
}


