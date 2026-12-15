use amadou_client_lib::{
  api_client::embedded_server::ApiClientEmbeddedServer, core::client::Client,
};
use amadou_common_lib::api::{
  matching_page::MatchingPage,
  matching_profile::MatchingProfile,
  matching_query::MatchingQuery,
  profile_sex_gender::{ProfileBirthSex, ProfileGender, ProfileSexGender},
  query_sex_gender::{QueryBirthSex, QueryGender, QuerySexGender},
  rpc::MatchingPageResult,
};
use color_eyre::eyre;
use tracing_error::ErrorLayer;
use tracing_subscriber::{
  fmt::format::FmtSpan, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, Layer, Registry,
};

fn setup_logger() -> eyre::Result<()> {
  #[expect(
    clippy::expect_used,
    reason = "static fallback EnvFilter directive is guaranteed valid"
  )]
  let env_filter = EnvFilter::try_from_default_env()
    .or_else(|_| EnvFilter::try_new("warn,amadou_server=info,server=info"))
    .expect("Failed to create EnvFilter");
  let format_layer = tracing_subscriber::fmt::layer()
    .with_test_writer() // let `cargo test` capture the output
    .with_span_events(FmtSpan::NONE)
    .with_filter(env_filter);

  let subscriber = Registry::default()
    .with(ErrorLayer::default())
    .with(format_layer);

  subscriber.init();

  Ok(())
}

#[cfg(feature = "embedded_server")]
#[tokio::test]
async fn basic() -> eyre::Result<()> {
  setup_logger()?;

  let client = Client::<ApiClientEmbeddedServer>::new("", 0, false, "en_US".to_string()).await?;
  let matching_profile = MatchingProfile {
    birth_year: 1990,
    sex_gender: ProfileSexGender {
      birth_sex: ProfileBirthSex::Male,
      gender: ProfileGender::Male,
    },
    geolocalisation: Some((0.0, 0.0)),
  };

  let mut client = client
    .signup("a", "a", matching_profile.clone())
    .await
    .unwrap();

  client
    .set_user_matching_query(MatchingQuery {
      search_distance: 1000.0,
      birth_year_min: 1990,
      birth_year_max: 2000,
      sex_gender: QuerySexGender {
        birth_sex: QueryBirthSex {
          female: true,
          male: true,
          other_or_unspecified: true,
        },
        gender: QueryGender {
          female: true,
          male: true,
          other_or_unspecified: true,
        },
      },
    })
    .await
    .unwrap();

  let mut all_user_ids = Vec::new();
  while let MatchingPageResult::Ok { mut user_ids } =
    client.get_matching_page(MatchingPage::Next).await.unwrap()
  {
    all_user_ids.append(&mut user_ids);
  }

  assert_eq!(all_user_ids.len(), 1);

  client
    .user_secret_data
    .kv
    .insert("k".to_string(), "secret-val".to_string());
  client.set_secret_data().await.unwrap();

  client.update_credentials("b", "b").await.unwrap();

  let client = client.logout();

  // Negative login cases: wrong password, stale password, and unregistered email (dummy record).
  assert!(client.login("b", "wrong").await.is_err());
  assert!(client.login("b", "a").await.is_err());
  assert!(client.login("nonexistent", "pw").await.is_err());

  // Happy-path login verifies OPAQUE LoginStart/LoginFinish and export_key -> masterkey unseal.
  let authed = client.login("b", "b").await.unwrap();
  assert_eq!(authed.get_email().await.unwrap(), "b");
  assert_eq!(
    authed.user_secret_data.kv.get("k").map(String::as_str),
    Some("secret-val")
  );
  let client = authed.logout();

  client
    .signup("a", "a", matching_profile.clone())
    .await
    .unwrap();

  Ok(())
}
