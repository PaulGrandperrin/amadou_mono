use amadou_client_lib::core::client::{AuthedClient, Client};
use color_eyre::eyre;
use rustyline::{error::ReadlineError, DefaultEditor};
use tracing::error;
use tracing_error::ErrorLayer;
use tracing_subscriber::{
  fmt::format::FmtSpan, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, Layer, Registry,
};

pub fn setup_logger() -> eyre::Result<()> {
  let format_layer = tracing_subscriber::fmt::layer()
    .with_span_events(FmtSpan::NONE)
    .with_filter(
      EnvFilter::try_from_default_env()
        .or_else(|_| EnvFilter::try_new("info"))
        .expect("Failed to create EnvFilter"),
    );

  let r = Registry::default()
    .with(ErrorLayer::default())
    .with(format_layer);

  #[cfg(tokio_unstable)]
  let r = r.with(console_subscriber::spawn());

  r.init();
  Ok(())
}

enum CliClient {
  LoggedOut(Client),
  LoggedIn(AuthedClient),
}

fn main() -> eyre::Result<()> {
  color_eyre::install()?;
  setup_logger()?;

  let rt = tokio::runtime::Builder::new_current_thread()
    .enable_all()
    .build()?;

  let mut client = CliClient::LoggedOut(Client::new("localhost", 8080, false, "en_US".to_string()));

  let mut rl = DefaultEditor::new()?;
  if rl.load_history("history.txt").is_err() {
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
        let split_line = line.split_ascii_whitespace().collect::<Vec<_>>();
        let f = async {
          eyre::Ok(match client {
            CliClient::LoggedOut(client) => match split_line.as_slice() {
              ["login", username, password] => match client.login(username, password).await {
                Ok(authed_client) => {
                  println!("logged in");
                  CliClient::LoggedIn(authed_client)
                }
                Err(e) => {
                  error!("login failed: {:?}", e);
                  CliClient::LoggedOut(client)
                }
              },
              ["signup", username, password, birth_year] => {
                match client
                  .signup(username, password, birth_year.parse::<u16>()?)
                  .await
                {
                  Ok(authed_client) => {
                    println!("logged in");
                    CliClient::LoggedIn(authed_client)
                  }
                  Err(e) => {
                    error!("login failed: {:?}", e);
                    CliClient::LoggedOut(client)
                  }
                }
              }
              _ => {
                println!("invalid command");
                CliClient::LoggedOut(client)
              }
            },
            CliClient::LoggedIn(mut client) => match split_line.as_slice() {
              ["logout"] => {
                let client = client.logout();
                println!("logged out");
                CliClient::LoggedOut(client)
              }
              ["greet", name] => {
                println!("{:?}", client.greet(name).await);
                CliClient::LoggedIn(client)
              }
              ["update_credentials", email, password] => {
                match client.update_credentials(email, password).await {
                  Ok(()) => {
                    println!("credentials updated");
                    CliClient::LoggedIn(client)
                  }
                  Err(e) => {
                    error!("update credentials failed: {:?}", e);
                    CliClient::LoggedIn(client)
                  }
                }
              }
              ["get_email"] => {
                println!("{:?}", client.get_email().await);
                CliClient::LoggedIn(client)
              }
              ["get_secret_data"] => {
                println!("{:?}", client.get_secret_data().await);
                CliClient::LoggedIn(client)
              }
              ["set_secret_data"] => match client.set_secret_data().await {
                Ok(()) => {
                  println!("secret data set");
                  CliClient::LoggedIn(client)
                }
                Err(e) => {
                  error!("set secret data failed: {:?}", e);
                  CliClient::LoggedIn(client)
                }
              },
              ["get_birth_year"] => {
                println!("{:?}", client.get_birth_year().await);
                CliClient::LoggedIn(client)
              }
              ["set_birth_year", year] => match client.set_birth_year(year.parse::<u16>()?).await {
                Ok(()) => {
                  println!("birth year set");
                  CliClient::LoggedIn(client)
                }
                Err(e) => {
                  error!("set birth year failed: {:?}", e);
                  CliClient::LoggedIn(client)
                }
              },
              ["set_geoloc"] => match client.set_geolocalisation(None).await {
                Ok(()) => {
                  println!("geoloc set");
                  CliClient::LoggedIn(client)
                }
                Err(e) => {
                  error!("set geoloc failed: {:?}", e);
                  CliClient::LoggedIn(client)
                }
              },
              ["set_geoloc", lat, lng] => match client
                .set_geolocalisation(Some((lat.parse::<f64>()?, lng.parse::<f64>()?)))
                .await
              {
                Ok(()) => {
                  println!("geoloc set");
                  CliClient::LoggedIn(client)
                }
                Err(e) => {
                  error!("set geoloc failed: {:?}", e);
                  CliClient::LoggedIn(client)
                }
              },
              _ => {
                println!("invalid command");
                CliClient::LoggedIn(client)
              }
            },
          })
        };
        rt.block_on(f)?
      }
      Err(ReadlineError::Interrupted) => {
        println!("CTRL-C");
        break;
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
  rl.save_history("history.txt")?;
  Ok(())
}
