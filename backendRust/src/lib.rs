mod app;
pub mod config;
pub mod models;
#[path = "../database/seeders/mod.rs"]
pub mod seeders;
pub mod testing;
pub mod vouchers;

pub use app::{configure, create};
