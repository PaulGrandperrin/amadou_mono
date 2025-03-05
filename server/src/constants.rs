pub const FDB_KEY_OPAQUE_SETUP: &str = "opaque_setup";
pub const FDB_KEY_SERVER_SECRET: &str = "server_secret";

#[cfg(debug_assertions)]
pub const FDB_DIRECTORY: &str = "dev_amadou_v0";
#[cfg(not(debug_assertions))]
pub const FDB_DIRECTORY: &str = "prod_amadou_v0";