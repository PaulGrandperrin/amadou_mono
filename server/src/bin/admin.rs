use amadou_api::opaque::OpaqueConf;
use amadou_server::{constants::FDB_DIRECTORY, db::Db, setup_logger};
use clap::{Parser, Subcommand};
use color_eyre::eyre;
use opaque_ke::{rand::{self, rngs::OsRng, Rng}, ServerSetup};

#[derive(Debug, Parser)]
#[command(name = "admin", about = "administration commands")]
struct Args {
    #[command(subcommand)]
    command: Commands,
}
#[derive(Debug, Subcommand)]
enum Commands {
    CreateIdentityKey,
    CreateSecretKey,
    DropDatabase,
}

#[tokio::main]
async fn main() -> eyre::Result<()> {
    color_eyre::install()?;
    setup_logger()?;

    let mut rng = OsRng;
    let db = Db::new(&vec![String::from(FDB_DIRECTORY)]).await?;
    let txn = db.create_txn().await?;
    let args = Args::parse();

    match args.command {
      Commands::CreateIdentityKey => {
        let opaque_setup = ServerSetup::<OpaqueConf>::new(&mut rng);
        let opaque_setup_vec = opaque_setup.serialize().to_vec();
        
        // TODO maybe store in config file instead or a vault

        if ! txn.create_opaque_setup(&opaque_setup_vec).await? {
          tracing::error!("Opaque setup already exists");
        } else {
          txn.commit().await?;
          tracing::info!("Successfully created new opaque setup");
        }
      }
      Commands::CreateSecretKey => {
        let secret_key: [u8; 32] = rand::thread_rng().gen(); // 256bits

        // TODO maybe store in config file instead or a vault

        if ! txn.create_server_secret_key(&secret_key).await? {
          tracing::error!("Secret key already exists");
        } else {
          txn.commit().await?;
          tracing::info!("Successfully created new secret key");
        }
      }
      Commands::DropDatabase => {
        txn.drop_database();
        txn.commit().await?;
        tracing::info!("Database dropped successfully");
      }
    }

    Ok(())
}
