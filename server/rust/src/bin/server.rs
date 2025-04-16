// #![forbid(unsafe_code)]
#![allow(
dead_code,
// unused_imports,
// unused_variables,
// unused_mut,
// unreachable_code,
// unused_parens,
// unused_must_use,
// unused_assignments,
// unused_doc_comments
)]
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
  #[arg(short, long)]
  drop: bool,
  #[arg(short, long)]
  init: bool,
}

fn main() -> eyre::Result<()> {
  color_eyre::install()?;
  setup_logger()?;
  let args = Args::parse();

  tokio::runtime::Builder::new_multi_thread()
    .enable_all()
    .build()
    .unwrap()
    .block_on(async {
      match args.backend {
        Backend::Optimemdb => {
          let db = OptiMemDb::new().await?;
          let txn = db.create_app_txn().await?;
          txn.init().await?;
          txn.commit().await?;
          let core = Arc::new(Core::new(db).await?);
          http_server::http_server(core, 8080).await
        }
        Backend::Pessmemdb => {
          let db = PessMemDb::new().await?;
          let txn = db.create_app_txn().await?;
          txn.init().await?;
          txn.commit().await?;
          let core = Arc::new(Core::new(db).await?);
          http_server::http_server(core, 8080).await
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
          http_server::http_server(core, 8080).await
        }
      }
    })?;

  Ok(())
}
