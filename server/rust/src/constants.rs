#[cfg(debug_assertions)]
pub const FDB_DIRECTORY: &str = "dev_amadou_v0";
#[cfg(not(debug_assertions))]
pub const FDB_DIRECTORY: &str = "prod_amadou_v0";
