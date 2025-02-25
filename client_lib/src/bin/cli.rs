use amadou_api::Greet;
use amadou_client_lib::api_client::ApiClient;
use rustyline::{error::ReadlineError, DefaultEditor};
use tracing::{info, error};
use tracing_error::ErrorLayer;
use tracing_subscriber::{fmt::format::FmtSpan, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, Layer, Registry};

pub fn setup_logger() -> eyre::Result<()> {
  let format_layer = tracing_subscriber::fmt::layer()
    .with_span_events(FmtSpan::NONE)
    .with_filter(
      EnvFilter::from_default_env()
        .add_directive("info".parse()?)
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

    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    
    let client = ApiClient::new("localhost", 8080, false);
    // let client = ApiClient::new("api.amadou.grandperrin.fr", 443, true);

    let mut rl = DefaultEditor::new()?;
    if rl.load_history("history.txt").is_err() {
        println!("No previous history.");
    }
    loop {
        //let readline = rl.readline(&format!("{}> ", client.get_username()?.unwrap_or_default()));
        let readline = rl.readline("> ");
        match readline {
            Ok(line) => {
                rl.add_history_entry(line.as_str())?;
                let f = async { match *line.split_ascii_whitespace().collect::<Vec<_>>().as_slice() {
                    ["greet", name] => {
                      client.call(Greet {name: name.to_owned() })
                        .await
                        // .and_then(|r| r.map_err(|e| eyre::eyre!("rpc error: {:?}", e)))
                    },
                    // ["signup", username, password] => client.signup(username, password).await.map(|e| format!("{:?}", e)),
                    // ["login", username, password] => client.login(username, password, false, false).await.map(|e| format!("{:?}", e)),
                    // ["login_uber", username, password] => client.login(username, password, true, false).await.map(|e| format!("{:?}", e)),
                    // ["login_recovery", recovery_key] => client.login_recovery(recovery_key, false, false).await.map(|e| format!("{:?}", e)),
                    // ["login_recovery_uber", recovery_key] => client.login_recovery(recovery_key, true, false).await.map(|e| format!("{:?}", e)),
                    // ["set_username_password", username, password] => client.set_username_password(username, password).await.map(|e| format!("{:?}", e)),
                    // ["change_recovery_key"] => client.change_recovery_key().await.map(|e| format!("{:?}", e)),
                    // ["rotate_master_key"] => client.rotate_master_key().await.map(|e| format!("{:?}", e)),
                    // ["logout"] => Ok(format!("{:?}", client.logout())),
                    // ["hibp", password] => client_common::hibp(password).await.map(|e| format!("{:?}", e)),
                    // ["set_totp", uri] => {
                    //     let (secret, digits, algo, period) = parse_totp_uri(uri)?;
                    //     client.set_totp(&secret, digits, &algo, period).await.map(|e| format!("{:?}", e))
                    // },
                    // ["unset_totp"] => client.unset_totp().await.map(|e| format!("{:?}", e)),
                    // ["check_totp", uri, input] => common::crypto::totp::check_totp (uri, input).map(|e| format!("{:?}", e)),
                    _ => Err(eyre::eyre!("invalid command").into()),
                }};
                match rt.block_on(f) {
                    Ok(o) => info!("{:?}", o),
                    Err(e) => error!("Call error {}", e),
                }
            },
            Err(ReadlineError::Interrupted) => {
                println!("CTRL-C");
                break
            },
            Err(ReadlineError::Eof) => {
                println!("CTRL-D");
                break
            },
            Err(err) => {
                println!("Error: {:?}", err);
                break
            }
        }
    }
    rl.save_history("history.txt")?;
    Ok(())
}
