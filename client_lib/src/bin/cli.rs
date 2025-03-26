use amadou_client_lib::core::client::Client;
use color_eyre::eyre;
use rustyline::{error::ReadlineError, DefaultEditor};
use tracing::{error, info};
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

fn main() -> eyre::Result<()> {
  color_eyre::install()?;
  setup_logger()?;

  let rt = tokio::runtime::Builder::new_current_thread()
    .enable_all()
    .build()?;

  let client = Client::new("localhost", 8080, false, "en_US".to_string());
  let mut logged_state = None;

  let mut rl = DefaultEditor::new()?;
  if rl.load_history("history.txt").is_err() {
    println!("No previous history.");
  }
  loop {
    let readline = rl.readline(&format!(
      "{}> ",
      if let Some(_s) = &logged_state {
        "🟢"
      } else {
        "🔴"
      }
    ));
    match readline {
      Ok(line) => {
        rl.add_history_entry(line.as_str())?;
        let f = async {
          match *line.split_ascii_whitespace().collect::<Vec<_>>().as_slice() {
            ["greet", name] => {
              if let Some(s) = logged_state.clone() {
                client.greet(s, name).await
              } else {
                Err(eyre::eyre!("not logged in").into())
              }
            }
            ["signup", username, password] => client.signup(username, password).await.map(|e| {
              let o = format!("{:?}", e);
              logged_state = Some(e);
              o
            }),
            ["login", username, password] => client.login(username, password).await.map(|e| {
              let o = format!("{:?}", e);
              logged_state = Some(e);
              o
            }),
            ["logout"] => {
              logged_state = None;
              Ok("Logged out".to_string())
            }
            ["update_credentials", email, password] => {
              if let Some(s) = logged_state.clone() {
                client
                  .update_credentials(s, email, password)
                  .await
                  .map(|e| {
                    let o = format!("{:?}", e);
                    logged_state = Some(e);
                    o
                  })
              } else {
                Err(eyre::eyre!("not logged in").into())
              }
            }
            ["get_email"] => {
              if let Some(s) = logged_state.clone() {
                client.get_email(s).await.map(|e| format!("email is {}", e))
              } else {
                Err(eyre::eyre!("not logged in").into())
              }
            }
            ["get_secret_data"] => {
              if let Some(mut cls) = logged_state.clone() {
                client.get_secret_data(cls.clone()).await.map(|usd| {
                  let o = format!("{:?}", usd);
                  cls.user_secret_data = usd;
                  logged_state = Some(cls);
                  o
                })
              } else {
                Err(eyre::eyre!("not logged in").into())
              }
            }
            ["set_secret_data"] => {
              if let Some(s) = logged_state.clone() {
                client.set_secret_data(s).await?;
                Ok("secret data set".to_owned())
              } else {
                Err(eyre::eyre!("not logged in").into())
              }
            }
            [".set", key, value] => {
              if let Some(cls) = &mut logged_state {
                cls
                  .user_secret_data
                  .kv
                  .insert(key.to_owned(), value.to_owned());
                Ok("secret key set".to_owned())
              } else {
                Err(eyre::eyre!("not logged in").into())
              }
            }
            [".get_all"] => {
              if let Some(cls) = &mut logged_state {
                Ok(format!("{:?}", cls.user_secret_data))
              } else {
                Err(eyre::eyre!("not logged in").into())
              }
            }
            _ => Err(eyre::eyre!("invalid command").into()),
          }
        };
        match rt.block_on(f) {
          Ok(o) => info!("{:?}", o),
          Err(e) => error!("Call error {}", e),
        }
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
    }
  }
  rl.save_history("history.txt")?;
  Ok(())
}
