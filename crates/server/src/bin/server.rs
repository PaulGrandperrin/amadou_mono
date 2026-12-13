// #![forbid(unsafe_code)]
#![deny(unused_must_use)]

use std::sync::Arc;

use amadou_server::{
  core::Core,
  http_server,
  persistence::{
    fdb::db::FdbDb, opti_mem_db::db::OptiMemDb, pess_mem_db::db::PessMemDb, traits::DbTrait,
  },
  setup_logger,
};
use clap::{Parser, ValueEnum};
use color_eyre::eyre;

#[derive(Clone, ValueEnum)]
enum Backend {
  Foundationdb,
  Optimemdb,
  Pessmemdb,
}

#[derive(Parser)]
struct Args {
  #[arg(short, long, default_value = "foundationdb")]
  backend: Backend,
  #[arg(short, long, default_value_t = 8080)]
  port: u16,
  #[arg(short, long)]
  drop: bool,
  #[arg(short, long)]
  init: bool,
}

fn main() -> eyre::Result<()> {
  color_eyre::install()?;
  setup_logger()?;
  let args = Args::parse();

  let is_fdb = matches!(args.backend, Backend::Foundationdb);
  let res = tokio::runtime::Builder::new_multi_thread()
    .enable_all()
    .build()?
    .block_on(async {
      match args.backend {
        Backend::Optimemdb => {
          let db = OptiMemDb::new().await?;
          let txn = db.create_app_txn().await?;
          txn.init().await?;
          txn.commit().await?;
          let core = Arc::new(Core::new(db).await?);
          http_server::http_server(core, args.port).await
        }
        Backend::Pessmemdb => {
          let db = PessMemDb::new().await?;
          let txn = db.create_app_txn().await?;
          txn.init().await?;
          txn.commit().await?;
          let core = Arc::new(Core::new(db).await?);
          http_server::http_server(core, args.port).await
        }
        Backend::Foundationdb => {
          let db = FdbDb::new().await?;
          if args.drop {
            let txn = db.create_app_txn().await?;
            txn.drop_database();
            txn.commit().await?;
          }
          if args.init {
            let txn = db.create_app_txn().await?;
            txn.init().await?;
            txn.commit().await?;
          }
          let core = Arc::new(Core::new(db).await?);
          http_server::http_server(core, args.port).await
        }
      }
    });

  // Tokio runtime (and any FdbDb handles inside it) has now been dropped.
  if is_fdb {
    let stop_res = FdbDb::stop_network();
    if res.is_ok() {
      stop_res?;
    } else if let Err(err) = stop_res {
      tracing::error!(?err, "Failed to stop FoundationDB network cleanly");
    }
  }

  res
}
