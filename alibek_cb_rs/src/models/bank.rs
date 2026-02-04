use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::{error::DatabaseError, schema_capnp};

#[cfg_attr(debug_assertions, derive(Debug))]
#[derive(Serialize)]
pub(crate) struct Bank {
  pub(crate) id: i64,
  pub(crate) name: String,
  pub(crate) owner_id: String,

  pub(crate) created_at: DateTime<Utc>,
}
impl Bank {
  pub(crate) async fn create(
    pool: &sqlx::SqlitePool,
    bank_name: String,
    owner_id: String,
  ) -> Result<Self, DatabaseError> {
    return sqlx::query!(
      "INSERT INTO banks(name, owner_id) VALUES (?, ?) RETURNING *;",
      bank_name,
      owner_id
    )
    .fetch_one(pool)
    .await
    .map(|r| Self {
      id: r.id,
      name: r.name,
      owner_id: r.owner_id,
      created_at: r.created_at.and_utc(),
    })
    .map_err(Into::into);
  }

  pub(crate) async fn get_all(pool: &sqlx::SqlitePool) -> Result<Vec<Self>, DatabaseError> {
    return Ok(
      sqlx::query!("SELECT * FROM banks;")
        .fetch_all(pool)
        .await?
        .into_iter()
        .map(|r| {
          return Self {
            id: r.id,
            name: r.name,
            owner_id: r.owner_id,
            created_at: r.created_at.and_utc(),
          };
        })
        .collect::<Vec<Self>>(),
    );
  }

  pub(crate) async fn get_by_id<'e, E>(exec: &E, id: i64) -> Result<Self, DatabaseError>
  where
    E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    E: Copy, {
    return sqlx::query!("SELECT * FROM banks WHERE banks.id = ?", id)
      .fetch_one(*exec)
      .await
      .map(|r| Self {
        id: r.id,
        name: r.name,
        owner_id: r.owner_id,
        created_at: r.created_at.and_utc(),
      })
      .map_err(Into::into);
  }
  pub(crate) async fn get_by_name(
    pool: &sqlx::SqlitePool,
    bank_name: String,
  ) -> Result<Self, DatabaseError> {
    return sqlx::query!("SELECT * FROM banks WHERE banks.name = ?;", bank_name)
      .fetch_one(pool)
      .await
      .map(|r| {
        Ok(Self {
          id: r.id.ok_or_else(|| DatabaseError::Idk)?,
          name: r.name,
          owner_id: r.owner_id,
          created_at: r.created_at.and_utc(),
        })
      })?;
  }
}
impl Bank {
  pub(crate) fn write_capnp<'a>(self, mut b: schema_capnp::bank::Builder<'a>) {
    b.set_id(self.id);
    b.set_name(self.name);
    b.set_owner_id(self.owner_id);
    b.set_created_at(self.created_at.timestamp());
  }
}

#[cfg_attr(debug_assertions, derive(Debug))]
pub(crate) struct BankAuthority {
  pub(crate) bank_id: i64,
  pub(crate) user_id: String,
}
impl BankAuthority {
  pub(crate) async fn create<'e, E>(
    exec: E,
    bank_id: i64,
    user_id: String,
  ) -> Result<BankAuthority, DatabaseError>
  where
    E: sqlx::Executor<'e, Database = sqlx::Sqlite>, {
    return sqlx::query!(
      "INSERT INTO bank_authorities(bank_id, user_id) VALUES (?, ?) RETURNING *;",
      bank_id,
      user_id,
    )
    .fetch_one(exec)
    .await
    .map(|r| Self {
      bank_id: r.bank_id,
      user_id: r.user_id,
    })
    .map_err(Into::into);
  }

  pub(crate) async fn get_bank_authorities<'e, E>(
    exec: E,
    bank_id: i64,
  ) -> Result<Vec<Self>, DatabaseError>
  where
    E: sqlx::Executor<'e, Database = sqlx::Sqlite>, {
    return Ok(
      sqlx::query!(
        "SELECT * FROM bank_authorities WHERE bank_authorities.bank_id = ?;",
        bank_id
      )
      .fetch_all(exec)
      .await?
      .into_iter()
      .map(|r| Self {
        bank_id: r.bank_id,
        user_id: r.user_id,
      })
      .collect(),
    );
  }

  pub(crate) async fn is_authorized<'e, E>(
    exec: E,
    bank_id: i64,
    user_id: String,
  ) -> Result<bool, DatabaseError>
  where
    E: sqlx::Executor<'e, Database = sqlx::Sqlite>,
    E: Copy, {
    let bank = Bank::get_by_id(&exec, bank_id).await?;
    if bank.owner_id.eq_ignore_ascii_case(&user_id) {
      return Ok(true);
    }

    let bank_authorities = Self::get_bank_authorities(exec, bank_id).await?;

    for bank_authority in bank_authorities.into_iter() {
      if bank_authority.user_id.eq_ignore_ascii_case(&user_id) {
        return Ok(true);
      }
    }

    return Ok(false);
  }
}

#[cfg_attr(debug_assertions, derive(Debug))]
pub(crate) struct BankSecurity {
  pub(crate) id: String,
  pub(crate) bank_id: i64,

  pub(crate) created_at: DateTime<Utc>,
}
impl BankSecurity {
  pub(crate) async fn create<'e, E>(
    exec: E,
    id: String,
    bank_id: i64,
  ) -> Result<Self, DatabaseError>
  where
    E: sqlx::Executor<'e, Database = sqlx::Sqlite>, {
    if id.contains('-') {
      return Err(DatabaseError::InvalidInput);
    };

    return sqlx::query!(
      "INSERT INTO bank_securities(id, bank_id) VALUES (?, ?) RETURNING *;",
      id,
      bank_id
    )
    .fetch_one(exec)
    .await
    .map(|r| Self {
      id: r.id,
      bank_id: r.bank_id,

      created_at: r.created_at.and_utc(),
    })
    .map_err(Into::into);
  }

  pub(crate) async fn get_all<'e, E>(exec: E) -> Result<Vec<Self>, DatabaseError>
  where
    E: sqlx::Executor<'e, Database = sqlx::Sqlite>, {
    return Ok(
      sqlx::query!("SELECT * FROM bank_securities;")
        .fetch_all(exec)
        .await?
        .into_iter()
        .map(|r| Self {
          id: r.id,
          bank_id: r.bank_id,

          created_at: r.created_at.and_utc(),
        })
        .collect(),
    );
  }
  pub(crate) async fn get_by_bank_id<'e, E>(
    exec: E,
    bank_id: i64,
  ) -> Result<Vec<Self>, DatabaseError>
  where
    E: sqlx::Executor<'e, Database = sqlx::Sqlite>, {
    return Ok(
      sqlx::query!(
        "SELECT * FROM bank_securities WHERE bank_securities.bank_id = ?;",
        bank_id
      )
      .fetch_all(exec)
      .await?
      .into_iter()
      .map(|r| Self {
        id: r.id,
        bank_id: r.bank_id,

        created_at: r.created_at.and_utc(),
      })
      .collect(),
    );
  }
}
