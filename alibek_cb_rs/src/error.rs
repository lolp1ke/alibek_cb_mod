use std::io;

use actix_web::ResponseError;
use thiserror::Error;

#[derive(Debug)]
#[derive(Error)]
pub(crate) enum Error {
  #[error(transparent)]
  Io(#[from] io::Error),
  #[error(transparent)]
  Database(#[from] DatabaseError),
  #[error(transparent)]
  Math(#[from] MathError),
  #[error("Invalid input")]
  InvalidInput,
}
impl From<sqlx::Error> for Error {
  fn from(value: sqlx::Error) -> Self {
    return Self::Database(value.into());
  }
}
impl ResponseError for Error {}

#[derive(Debug)]
#[derive(Error)]
pub enum DatabaseError {
  #[error("Duplicate record")]
  Duplicate,

  #[error("Not found")]
  NotFound,

  #[error("idk")]
  Idk,

  #[error("Invalid input")]
  InvalidInput,

  #[error(transparent)]
  Sqlx(#[from] sqlx::Error),
}

#[derive(Debug)]
#[derive(Error)]
pub enum MathError {
  #[error("Overflow")]
  Overflow,

  #[error("Underflow")]
  Underflow,

  #[error("Division by Zero")]
  ZeroDiv,

  #[error("Downcast failed")]
  Downcast,
}
