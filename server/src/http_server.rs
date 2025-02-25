use std::{sync::Arc, time::Duration};

use color_eyre::eyre::{self};
use poem::{handler, listener::TcpListener, middleware::Cors, post, web::Data, EndpointExt, Route};
use tokio::signal::unix::SignalKind;
use tracing::warn;

use crate::core::Core;

const HTTP_PATH: &str = "api/v1";

#[handler]
async fn api_endpoint(core: Data<&Arc<Core>>, body: Vec<u8>) -> Vec<u8> {
  core.api_dispatcher(&body).await
}

pub async fn http_server(core: Arc<Core>, port: u16) -> eyre::Result<()> {
  let app = Route::new()
    .at(HTTP_PATH, post(api_endpoint))
    .with(poem::middleware::Tracing)
    //.with(poem::middleware::OpenTelemetryTracing::new(opentelemetry::global::tracer("apiserver")))
    .data(core);

  #[cfg(debug_assertions)]
  let app = app.with(
    Cors::new() // by default allows all
  );
  #[cfg(not(debug_assertions))]
  let app = app.with(
    Cors::new().allow_origin("https://amadou.grandperrin.fr")
  );

  poem::Server::new(TcpListener::bind(format!("0.0.0.0:{}", port)))
    .run_with_graceful_shutdown(
      app,
      async move {
        // let _ = tokio::signal::ctrl_c().await; // SIGINT, we actually don't want this in an interactive context
        // equivalent code for SIGTERM used by systemd:
        if let Ok(mut signal) = tokio::signal::unix::signal(SignalKind::terminate()) {
          signal.recv().await;
        } 
      },
      Some(Duration::from_secs(10)),
    ).await?;

  Ok(())
}
