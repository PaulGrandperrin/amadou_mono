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
  constants::FDB_DIRECTORY,
  core::Core,
  http_server,
  persistence::{fdb::db::FdbDb, membtree::db::MemDb, traits::DbTrait},
  setup_logger,
};
use clap::Parser;
use color_eyre::eyre;

#[derive(Parser)]
struct Args {
  #[arg(short, long)]
  memdb: bool,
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
      if args.memdb {
        let db = MemDb::new();
        db.init().await?;
        let core = Arc::new(Core::new(db).await?);
        http_server::http_server(core, 8080).await
      } else {
        let db = FdbDb::new(&vec![String::from(FDB_DIRECTORY)]).await?;
        let core = Arc::new(Core::new(db).await?);
        http_server::http_server(core, 8080).await
      }
    })?;

  Ok(())
}
