use amadou_client_lib::{
  api_client::{http::ApiClientHttp, trait_::ApiClientTrait},
  api_error::{ApiError, ApiResult},
  core::client::{AuthedClient, Client},
};
use amadou_common_lib::api::{matching_profile::MatchingProfile, matching_query::MatchingQuery};
use clap::{Parser, ValueEnum};
use color_eyre::eyre;
use rustyline::{error::ReadlineError, DefaultEditor};
use tracing::{error, info};
use tracing_error::ErrorLayer;
use tracing_subscriber::{
  fmt::format::FmtSpan, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, Layer, Registry,
};

pub fn setup_logger() -> eyre::Result<()> {
  #[expect(
    clippy::expect_used,
    reason = "static fallback EnvFilter directive is guaranteed valid"
  )]
  let env_filter = EnvFilter::try_from_default_env()
    .or_else(|_| EnvFilter::try_new("info"))
    .expect("Failed to create EnvFilter");
  let format_layer = tracing_subscriber::fmt::layer()
    .with_span_events(FmtSpan::NONE)
    .with_filter(env_filter);

  let r = Registry::default()
    .with(ErrorLayer::default())
    .with(format_layer);

  #[cfg(tokio_unstable)]
  let r = r.with(console_subscriber::spawn());

  r.init();
  Ok(())
}

enum CliClient<AC: ApiClientTrait> {
  LoggedOut(Client<AC>),
  LoggedIn(AuthedClient<AC>),
}

#[derive(Clone, ValueEnum)]
enum Backend {
  Foundationdb,
  Optimemdb,
  Pessmemdb,
}

#[derive(Parser)]
struct Args {
  #[arg(short, long)]
  embedded_server: bool,
}

fn main() -> eyre::Result<()> {
  color_eyre::install()?;
  setup_logger()?;
  let args = Args::parse();

  let rt = tokio::runtime::Builder::new_current_thread()
    .enable_all()
    .build()?;

  if args.embedded_server {
    #[cfg(feature = "embedded_server")]
    {
      rt.block_on(async_main::<
        amadou_client_lib::api_client::embedded_server::ApiClientEmbeddedServer,
      >())
    }
    #[cfg(not(feature = "embedded_server"))]
    panic!("`embedded_server` feature is not enabled");
  } else {
    rt.block_on(async_main::<ApiClientHttp>())
  }
}

const HISTORY_FILE: &str = "cli.history";

async fn async_main<AC: ApiClientTrait>() -> eyre::Result<()> {
  let mut client =
    CliClient::LoggedOut(Client::<AC>::new("localhost", 8080, false, "en_US".to_string()).await?);

  let mut rl = DefaultEditor::new()?;
  if rl.load_history(HISTORY_FILE).is_err() {
    println!("No previous history.");
  }
  loop {
    let readline = rl.readline(&format!(
      "{}> ",
      match &client {
        CliClient::LoggedIn(_) => "🟢",
        CliClient::LoggedOut(_) => "🔴",
      }
    ));
    client = match readline {
      Ok(line) => {
        rl.add_history_entry(line.as_str())?;
        let (client, res) = exec_line(client, line).await;
        match res {
          Ok(Some(msg)) => info!(msg),
          Ok(None) => {}
          Err(e) => error!(%e),
        }
        client
      }
      Err(ReadlineError::Interrupted) => {
        println!("CTRL-C");
        client
      }
      Err(ReadlineError::Eof) => {
        println!("CTRL-D");
        break;
      }
      Err(err) => {
        println!("Error: {:?}", err);
        break;
      }
    };
  }
  rl.save_history(HISTORY_FILE)?;
  Ok(())
}

async fn exec_line<AC: ApiClientTrait>(
  client: CliClient<AC>,
  line: String,
) -> (CliClient<AC>, ApiResult<Option<String>>) {
  let split_line = line.split_ascii_whitespace().collect::<Vec<_>>();
  match client {
    CliClient::LoggedOut(client) => match exec_line_logged_out(&client, split_line).await {
      Ok((msg, Some(c))) => (CliClient::LoggedIn(c), Ok(msg)),
      Ok((msg, None)) => (CliClient::LoggedOut(client), Ok(msg)),
      Err(e) => (CliClient::LoggedOut(client), Err(e)),
    },
    CliClient::LoggedIn(mut client) => match exec_line_logged_in(&mut client, split_line).await {
      Ok((msg, Some(c))) => (CliClient::LoggedOut(c), Ok(msg)),
      Ok((msg, None)) => (CliClient::LoggedIn(client), Ok(msg)),
      Err(e) => (CliClient::LoggedIn(client), Err(e)),
    },
  }
}

async fn exec_line_logged_out<AC: ApiClientTrait>(
  client: &Client<AC>,
  split_line: Vec<&str>,
) -> ApiResult<(Option<String>, Option<AuthedClient<AC>>)> {
  match split_line.as_slice() {
    ["login", username, password] => Ok((None, Some(client.login(username, password).await?))),
    ["signup", username, password, birth_year, sex_gender] => Ok((
      None,
      Some(
        client
          .signup(
            username,
            password,
            MatchingProfile {
              birth_year: birth_year.parse()?,
              sex_gender: sex_gender.parse()?,
              geolocalisation: None,
            },
          )
          .await?,
      ),
    )),
    _ => Err(ApiError::new().with_msg("invalid command")),
  }
}

async fn exec_line_logged_in<AC: ApiClientTrait>(
  client: &mut AuthedClient<AC>,
  split_line: Vec<&str>,
) -> ApiResult<(Option<String>, Option<Client<AC>>)> {
  match split_line.as_slice() {
    ["logout"] => Ok((None, Some(client.logout()))),
    ["greet", name] => client.greet(name).await.map(|msg| (Some(msg), None)),
    ["update_credentials", email, password] => client
      .update_credentials(email, password)
      .await
      .map(|_| (None, None)),
    ["get_email"] => client.get_email().await.map(|email| (Some(email), None)),
    ["get_secret_data"] => client.get_secret_data().await.map(|()| (None, None)),
    ["set_secret_data"] => client.set_secret_data().await.map(|()| (None, None)),
    [".set", key, value] => {
      client
        .user_secret_data
        .kv
        .insert(key.to_string(), value.to_string());
      Ok((None, None))
    }
    [".get_all"] => Ok((Some(format!("{:?}", client.user_secret_data)), None)),
    ["get_matching_profile"] => client
      .get_matching_profile()
      .await
      .map(|p| (Some(format!("{:?}", p)), None)),
    ["set_matching_profile", birth_year, sex_gender] => client
      .set_matching_profile(MatchingProfile {
        birth_year: birth_year.parse()?,
        sex_gender: sex_gender.parse()?,
        geolocalisation: None,
      })
      .await
      .map(|()| (None, None)),
    ["set_matching_profile", birth_year, sex_gender, lat, lng] => client
      .set_matching_profile(MatchingProfile {
        birth_year: birth_year.parse()?,
        sex_gender: sex_gender.parse()?,
        geolocalisation: Some((lat.parse()?, lng.parse()?)),
      })
      .await
      .map(|()| (None, None)),
    ["get_matching_query"] => client
      .get_matching_query()
      .await
      .map(|p| (Some(format!("{:?}", p)), None)),
    ["set_matching_query", search_distance, birth_year_min, birth_year_max, sex_gender] => client
      .set_user_matching_query(MatchingQuery {
        search_distance: search_distance.parse()?,
        birth_year_min: birth_year_min.parse()?,
        birth_year_max: birth_year_max.parse()?,
        sex_gender: sex_gender.parse()?,
      })
      .await
      .map(|()| (None, None)),
    ["get_matching_page", page] => client
      .get_matching_page(page.parse()?)
      .await
      .map(|user_ids| (Some(format!("{:?}", user_ids)), None)),
    _ => Err(ApiError::new().with_msg("invalid command")),
  }
}
