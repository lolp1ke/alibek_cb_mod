#![feature(mutex_data_ptr)]
mod error;
mod exports;
mod models;
mod responses;
mod routes;

pub mod schema_capnp {
  include!(concat!(env!("OUT_DIR"), "/schema_capnp.rs"));
}

// use ron::ser::PrettyConfig;
use std::sync::{Arc, LazyLock, Mutex};

// static DB: OnceLock<Option<sqlx::SqlitePool>> = OnceLock::new();
static DB: LazyLock<Mutex<Option<Arc<sqlx::SqlitePool>>>> = LazyLock::new(|| Mutex::new(None));
pub(crate) fn pool() -> Arc<sqlx::SqlitePool> {
  // return DB
  //   .get()
  //   .expect("Db must be connected in order to use this function")
  //   .as_ref()
  //   .expect("world must be joined");

  return DB.lock().unwrap().as_ref().cloned().unwrap();
}

// const RON_PRETTY_CONFIG: LazyLock<PrettyConfig> = LazyLock::new(|| {
//   PrettyConfig::new()
//     .depth_limit(5)
//     .new_line("\n")
//     .indentor("  ")
//     .separator(" ")
//     .struct_names(false)
//     .separate_tuple_members(false)
//     .enumerate_arrays(true)
//     .compact_arrays(true)
//     .escape_strings(true)
//     .compact_structs(false)
//     .compact_maps(false)
//     .number_suffixes(false)
// });
