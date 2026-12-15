use amadou_server::persistence::{fdb::db::FdbDb, traits::DbTrait};
use color_eyre::eyre;
use rustyline::{error::ReadlineError, DefaultEditor};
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

fn main() -> eyre::Result<()> {
  color_eyre::install()?;
  setup_logger()?;

  let rt = tokio::runtime::Builder::new_current_thread()
    .enable_all()
    .build()?;

  rt.block_on(async_main())
}

const HISTORY_FILE: &str = "dbcli.history";

async fn async_main() -> eyre::Result<()> {
  let db = FdbDb::new().await?;

  let mut rl = DefaultEditor::new()?;
  if rl.load_history(HISTORY_FILE).is_err() {
    println!("No previous history.");
  }
  loop {
    let readline = rl.readline("> ");
    match readline {
      Ok(line) => {
        rl.add_history_entry(line.as_str())?;

        let txn = db.create_app_txn().await?;
        let v = txn.debug_starts_with(&line).await?;
        v.iter().for_each(|(k, v)| println!("{} => {}", k, v));
      }
      Err(ReadlineError::Interrupted) => {
        println!("CTRL-C");
        // break;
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
