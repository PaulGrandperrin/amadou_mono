#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use amadou_client_lib::api_client::http::ApiClientHttp;
use amadou_client_lib::api_error::ApiError;
use amadou_client_lib::core::client::AuthedClientStatePacked;
use amadou_client_lib::core::client::{AuthedClient, Client};
use amadou_common_lib::api::error_response::{ErrorAction, RpcError};
use amadou_common_lib::api::matching_profile::MatchingProfile;
use amadou_common_lib::api::profile_sex_gender::{
  ProfileBirthSex, ProfileGender, ProfileSexGender,
};
use amadou_common_lib::newtypes::bytes_of::BytesOf;
use flutter_rust_bridge::frb;
use tracing::{error, info};
use tracing_error::ErrorLayer;
use tracing_subscriber::{
  fmt::format::FmtSpan, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, Layer, Registry,
};

fn init_tracing() {
  let format_layer = tracing_subscriber::fmt::layer();

  #[cfg(target_family = "wasm")]
  let format_layer = format_layer.with_timer(tracing_subscriber::fmt::time::UtcTime::rfc_3339()); // std::time is not available in wasm

  let format_layer = format_layer.with_span_events(FmtSpan::NONE).with_filter(
    EnvFilter::try_from_default_env()
      .or_else(|_| EnvFilter::try_new("info"))
      .unwrap_or_default(),
  );

  let subscriber = Registry::default()
    .with(ErrorLayer::default())
    .with(format_layer);

  #[cfg(target_os = "android")]
  let subscriber = subscriber
    // .with(tracing_android_trace::AndroidTraceLayer::new()) // fails at running, not finding symbol
    // .with(tracing_android_trace::AndroidTraceAsyncLayer::new())
    .with(tracing_android::layer("org.cachou.amadou").ok());

  // #[cfg(target_family = "wasm")]
  // let subscriber  = subscriber.with(wasm_tracing::WasmLayer::default()); // already done by FRB

  // Ignore error if tracing was already initialized (e.g. across hot restarts or tests).
  drop(subscriber.try_init());
}

#[frb(init)]
pub fn init_app() {
  init_tracing();
  flutter_rust_bridge::setup_default_user_utils();
}

type ApiClient = ApiClientHttp;

fn log_api_error(operation: &str, err: ApiError) -> RpcError {
  if let Some(eyre_error) = err.eyre_error {
    error!("{operation} failed: {:?}", eyre_error);
  }
  err.rpc_error
}

pub struct FfiClient {
  client: Client<ApiClient>,
  // db: Box<dyn Fn(String) -> DartFnFuture<u32> + Send + Sync>,
}

pub struct FfiAuthedClient {
  client: AuthedClient<ApiClient>,
  // db: Box<dyn Fn(String) -> DartFnFuture<u32> + Send + Sync>,
}

impl FfiAuthedClient {
  #[frb(sync)]
  pub fn new(client: FfiClient, packed_state: Vec<u8>) -> Result<Self, RpcError> {
    AuthedClient::from_packed_state(
      client.client,
      BytesOf::<AuthedClientStatePacked>::from(packed_state),
    )
    .map(|client| Self { client })
    .map_err(|e| log_api_error("Restore auth state", e))
  }

  #[frb(sync)]
  pub fn get_packed_state(&self) -> Result<Vec<u8>, RpcError> {
    self
      .client
      .get_packed_state()
      .map(|s| s.into_vec())
      .map_err(|e| log_api_error("Get state call", e))
  }

  pub async fn greet(&self, name: String) -> Result<String, RpcError> {
    // let count = (self.db)(name.clone()).await;
    self
      .client
      .greet(&name)
      .await
      // .map(|m| format!("{}, {} times", m, count))
      .map_err(|e| log_api_error("Greet call", e))
  }

  pub async fn get_email(&self) -> Result<String, RpcError> {
    self
      .client
      .get_email()
      .await
      .map_err(|e| log_api_error("Get email call", e))
  }

  pub async fn update_credentials(
    &mut self,
    email: String,
    password: String,
  ) -> Result<(), RpcError> {
    self
      .client
      .update_credentials(&email, &password)
      .await
      .map_err(|e| log_api_error("Update credentials call", e))
  }
}

impl FfiClient {
  pub async fn new(
    host: String,
    port: u16,
    ssl: bool, /*, cb: impl Fn(String) -> DartFnFuture<u32> + Send + Sync + 'static */
  ) -> Result<Self, RpcError> {
    info!(host, port, ssl, "Creating FfiClient");
    Client::new(&host, port, ssl, "en_US".to_owned())
      .await
      .map(|client| Self {
        client,
        // db: Box::new(cb),
      })
      .map_err(|e| {
        error!("Client initialization failed: {:?}", e);
        RpcError {
          message: None,
          action: ErrorAction::None,
        }
      })
  }

  pub async fn login(
    &mut self,
    email: String,
    password: String,
  ) -> Result<FfiAuthedClient, RpcError> {
    self
      .client
      .login(&email, &password)
      .await
      .map(|c| FfiAuthedClient { client: c })
      .map_err(|e| log_api_error("Login call", e))
  }

  pub async fn signup(
    &mut self,
    email: String,
    password: String,
  ) -> Result<FfiAuthedClient, RpcError> {
    self
      .client
      .signup(
        &email,
        &password,
        MatchingProfile {
          birth_year: 1900,
          sex_gender: ProfileSexGender {
            birth_sex: ProfileBirthSex::Male,
            gender: ProfileGender::Male,
          },
          geolocalisation: None,
        },
      )
      .await
      .map(|s| FfiAuthedClient { client: s })
      .map_err(|e| log_api_error("Signup call", e))
  }
}
