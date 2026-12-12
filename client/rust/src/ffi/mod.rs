#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use amadou_client_lib::api_client::http::ApiClientHttp;
use amadou_client_lib::core::client::AuthedClientStatePacked;
use amadou_client_lib::core::client::{AuthedClient, Client};
use amadou_common_lib::api::error_response::RpcError;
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

#[frb(init)]
pub fn init_app() {
  let format_layer = tracing_subscriber::fmt::layer();

  #[cfg(target_family = "wasm")]
  let format_layer = format_layer.with_timer(tracing_subscriber::fmt::time::UtcTime::rfc_3339()); // std::time is not available in wasm

  let format_layer = format_layer.with_span_events(FmtSpan::NONE).with_filter(
    EnvFilter::try_from_default_env()
      .or_else(|_| EnvFilter::try_new("info"))
      .expect("Failed to create EnvFilter"),
  );

  let subscriber = Registry::default()
    .with(ErrorLayer::default())
    .with(format_layer);

  #[cfg(target_os = "android")]
  let subscriber  = subscriber
    // .with(tracing_android_trace::AndroidTraceLayer::new()) // fails at running, not finding symbol
    // .with(tracing_android_trace::AndroidTraceAsyncLayer::new())
    .with(tracing_android::layer("org.cachou.amadou").unwrap()) // TODO handle error
  ;

  // #[cfg(target_family = "wasm")]
  // let subscriber  = subscriber.with(wasm_tracing::WasmLayer::default()); // already done by FRB

  let _ = subscriber.try_init();

  flutter_rust_bridge::setup_default_user_utils();
}

type ApiClient = ApiClientHttp;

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
    Ok(Self {
      client: AuthedClient::from_packed_state(
        client.client,
        BytesOf::<AuthedClientStatePacked>::from(packed_state),
      )
      .unwrap(), // TODO handle
    })
  }

  #[frb(sync)]
  pub fn get_packed_state(&self) -> Result<Vec<u8>, RpcError> {
    self
      .client
      .get_packed_state()
      .map(|s| s.into_vec())
      .map_err(|e| {
        if let Some(e) = e.eyre_error {
          error!("Get state call failed: {:?}", e);
        }
        e.rpc_error
      })
  }

  pub async fn greet(&self, name: String) -> Result<String, RpcError> {
    // let count = (self.db)(name.clone()).await;
    self
      .client
      .greet(&name)
      .await
      // .map(|m| format!("{}, {} times", m, count))
      .map_err(|e| {
        if let Some(e) = e.eyre_error {
          error!("Greet call failed: {:?}", e);
        }
        e.rpc_error
      })
  }

  pub async fn get_email(&self) -> Result<String, RpcError> {
    self.client.get_email().await.map_err(|e| {
      if let Some(e) = e.eyre_error {
        error!("Get email call failed: {:?}", e);
      }
      e.rpc_error
    })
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
      .map_err(|e| {
        if let Some(e) = e.eyre_error {
          error!("Update credentials call failed: {:?}", e);
        }
        e.rpc_error
      })
  }
}

impl FfiClient {
  #[expect(
    clippy::unwrap_used,
    reason = "TODO: return Result<FfiClient, RpcError> instead of panicking across FFI"
  )]
  pub async fn new(
    host: String,
    port: u16,
    ssl: bool, /*, cb: impl Fn(String) -> DartFnFuture<u32> + Send + Sync + 'static */
  ) -> Self {
    info!(host, port, ssl, "Creating FfiClient");
    Self {
      client: Client::new(&host, port, ssl, "en_US".to_owned())
        .await
        .unwrap(),
      // db: Box::new(cb),
    }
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
      .map_err(|e| {
        if let Some(e) = e.eyre_error {
          error!("Login call failed: {:?}", e);
        }
        e.rpc_error
      })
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
      .map_err(|e| {
        if let Some(e) = e.eyre_error {
          error!("Signup call failed: {:?}", e);
        }
        e.rpc_error
      })
  }
}
