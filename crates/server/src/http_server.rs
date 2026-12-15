use std::{sync::Arc, time::Duration};

use color_eyre::eyre::{self};
use poem::{
  error::ReadBodyError,
  handler,
  http::{header::CONTENT_LENGTH, HeaderMap},
  listener::TcpListener,
  middleware::Cors,
  post,
  web::Data,
  Body, Endpoint, EndpointExt, Route,
};
use tokio::signal::unix::SignalKind;

use crate::{core::Core, persistence::traits::DbTrait};

const HTTP_PATH: &str = "api/v1";

/// Hard upper bound on incoming RPC HTTP bodies (matches the FDB 1 MiB chunking ceiling).
const MAX_REQUEST_BODY_BYTES: usize = 1024 * 1024;

#[handler]
async fn api_endpoint<Db: DbTrait + Send + 'static>(
  core: Data<&Arc<Core<Db>>>,
  headers: &HeaderMap,
  body: Body,
) -> poem::Result<Vec<u8>> {
  // WHY: Reject declared oversized payloads upfront without requiring `Content-Length`, then
  // enforce the exact limit while streaming. `poem::middleware::SizeLimit` only checks the header
  // and rejects chunked requests with 411.
  if let Some(len) = headers
    .get(CONTENT_LENGTH)
    .and_then(|v| v.to_str().ok())
    .and_then(|s| s.parse::<u64>().ok())
  {
    if usize::try_from(len).map_or(true, |n| n > MAX_REQUEST_BODY_BYTES) {
      return Err(ReadBodyError::PayloadTooLarge.into());
    }
  }
  let body = body.into_bytes_limit(MAX_REQUEST_BODY_BYTES).await?;
  Ok(core.api_dispatcher(&body).await)
}

fn build_app<Db: DbTrait + Send + 'static>(core: Arc<Core<Db>>) -> impl Endpoint {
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

  app
}

pub async fn http_server<Db: DbTrait + Send + 'static>(
  core: Arc<Core<Db>>,
  port: u16,
) -> eyre::Result<()> {
  let app = build_app(core);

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

#[cfg(test)]
mod tests {
  use poem::{
    http::{Method, StatusCode, Uri},
    Request,
  };

  use super::*;
  use crate::persistence::opti_mem_db::db::OptiMemDb;

  async fn test_core() -> eyre::Result<Arc<Core<OptiMemDb>>> {
    let db = OptiMemDb::new().await?;
    let txn = db.create_app_txn().await?;
    txn.init().await?;
    txn.commit().await?;
    Ok(Arc::new(Core::new(db).await?))
  }

  #[tokio::test]
  async fn accepts_body_at_limit_and_rejects_oversized_stream() -> eyre::Result<()> {
    let app = build_app(test_core().await?);

    let at_limit = Request::builder()
      .method(Method::POST)
      .uri(Uri::from_static("/api/v1"))
      .body(vec![0u8; MAX_REQUEST_BODY_BYTES]);
    assert_eq!(app.get_response(at_limit).await.status(), StatusCode::OK);

    let over_limit = Request::builder()
      .method(Method::POST)
      .uri(Uri::from_static("/api/v1"))
      .body(vec![0u8; MAX_REQUEST_BODY_BYTES + 1]);
    assert_eq!(
      app.get_response(over_limit).await.status(),
      StatusCode::PAYLOAD_TOO_LARGE
    );

    Ok(())
  }

  #[tokio::test]
  async fn rejects_oversized_content_length_header_upfront() -> eyre::Result<()> {
    let app = build_app(test_core().await?);

    let req = Request::builder()
      .method(Method::POST)
      .uri(Uri::from_static("/api/v1"))
      .header(CONTENT_LENGTH, (MAX_REQUEST_BODY_BYTES + 1).to_string())
      .body(Vec::<u8>::new());
    assert_eq!(
      app.get_response(req).await.status(),
      StatusCode::PAYLOAD_TOO_LARGE
    );

    Ok(())
  }
}
