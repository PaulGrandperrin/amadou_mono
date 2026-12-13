use std::{sync::Arc, time::Duration};

use color_eyre::eyre::{self};
use poem::{handler, listener::TcpListener, middleware::Cors, post, web::Data, EndpointExt, Route};
use tokio::signal::unix::SignalKind;

use crate::{core::Core, persistence::traits::DbTrait};

const HTTP_PATH: &str = "api/v1";

#[handler]
async fn api_endpoint<Db: DbTrait + Send + 'static>(
  core: Data<&Arc<Core<Db>>>,
  body: Vec<u8>,
) -> Vec<u8> {
  core.api_dispatcher(&body).await
}

pub async fn http_server<Db: DbTrait + Send + 'static>(
  core: Arc<Core<Db>>,
  port: u16,
) -> eyre::Result<()> {
  let app = Route::new()
    .at(
      HTTP_PATH,
      post(
        api_endpoint::<Db>::default(), // https://github.com/poem-web/poem/issues/408#issuecomment-1276987248
      ),
    )
    .with(poem::middleware::Tracing)
    //.with(poem::middleware::OpenTelemetryTracing::new(opentelemetry::global::tracer("apiserver")))
    .data(core);

  #[cfg(debug_assertions)]
  let app = app.with(
    Cors::new(), // by default allows all
  );
  #[cfg(not(debug_assertions))]
  let app = app.with(Cors::new().allow_origin("https://amadou.grandperrin.fr"));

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
    )
    .await?;

  Ok(())
}
