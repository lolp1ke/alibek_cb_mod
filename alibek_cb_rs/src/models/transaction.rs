use chrono::{DateTime, Utc};

use crate::{error::DatabaseError, schema_capnp};

#[cfg_attr(debug_assertions, derive(Debug))]
#[derive(sqlx::FromRow)]
pub(crate) struct Transaction {
  pub(crate) id: i64,
  pub(crate) bank_id: i64,
  pub(crate) customer_id: String,

  pub(crate) notes: Option<String>,

  pub(crate) submitted_by: String,
  pub(crate) status: String,
  pub(crate) source: String,
  pub(crate) tx_hash: String,

  pub(crate) created_at: DateTime<Utc>,
}
impl Transaction {
  pub(crate) async fn create<'e, E>(
    exec: E,
    bank_id: i64,
    customer_id: String,
    notes: Option<String>,
    submitted_by: String,
    source: String,
  ) -> Result<Self, DatabaseError>
  where
    E: sqlx::Executor<'e, Database = sqlx::Sqlite>, {
    let created_at = Utc::now();
    let mut hasher = blake3::Hasher::new();
    hasher.update(bank_id.to_le_bytes().as_slice());
    hasher.update(customer_id.as_bytes());
    hasher.update(submitted_by.as_bytes());
    hasher.update(notes.as_deref().unwrap_or_else(|| "[empty]").as_bytes());
    hasher.update(created_at.timestamp().to_le_bytes().as_slice());

    let tx_hash_str = hasher.finalize().to_hex().to_string();

    return sqlx::query!(
      "INSERT INTO transactions(bank_id, customer_id, notes, submitted_by, source, tx_hash, created_at) VALUES (?, ?, ?, ?, ?, ?, ?) RETURNING *;",
      bank_id,
      customer_id,

      notes,

      submitted_by,
      source,
      tx_hash_str,

      created_at,
    ).fetch_one(exec).await.map(|r| Ok::<Self, DatabaseError>(Self {
      id: r.id.ok_or_else(|| DatabaseError::Idk)?,
      bank_id: r.bank_id,
      customer_id: r.customer_id,

      notes: r.notes,

      submitted_by: r.submitted_by,
      status: r.status,
      source: r.source,
      tx_hash: r.tx_hash,

      created_at: r.created_at.and_utc(),
    }))?;
  }
}
impl Transaction {
  pub(crate) fn write_capnp<'a>(self, mut b: schema_capnp::transaction::Builder<'a>) {
    b.set_id(self.id);
    b.set_bank_id(self.bank_id);
    b.set_customer_id(self.customer_id);

    b.set_notes(self.notes.unwrap_or_default());

    b.set_submitted_by(self.submitted_by);
    b.set_source(self.source);
    b.set_tx_hash(self.tx_hash);
  }
}

#[cfg_attr(debug_assertions, derive(Debug))]
pub(crate) struct SwapTransaction {
  transaction_id: i64,
  trade_pair_id: i64,

  x_delta: i64,
  y_delta: i64,
}
impl SwapTransaction {
  pub(crate) async fn create<'e, E>(
    exec: E,

    transaction_id: i64,
    trade_pair_id: i64,

    x_delta: i64,
    y_delta: i64,
  ) -> Result<Self, DatabaseError>
  where
    E: sqlx::Executor<'e, Database = sqlx::Sqlite>, {
    return sqlx::query!(
      "INSERT INTO swap_transactions(transaction_id, trade_pair_id, x_delta, y_delta) VALUES (?, ?, ?, ?) RETURNING *;",
      transaction_id,
      trade_pair_id,
      x_delta,
      y_delta
    ).fetch_one(exec).await.map(|r| Ok(Self {
      transaction_id: r.transaction_id.ok_or_else(|| DatabaseError::Idk)?,
      trade_pair_id: r.trade_pair_id,
      x_delta:r. x_delta,
      y_delta: r.y_delta,
    }))?;
  }
}
impl SwapTransaction {
  pub(crate) fn write_capnp<'a>(self, mut b: schema_capnp::swap_transaction::Builder<'a>) {
    b.set_transaction_id(self.transaction_id);
    b.set_trade_pair_id(self.trade_pair_id);

    b.set_x_delta(self.x_delta);
    b.set_y_delta(self.y_delta);
  }
}

#[cfg_attr(debug_assertions, derive(Debug))]
pub(crate) struct AuditTransaction {
  pub(crate) transaction_id: i64,
  pub(crate) security_id: String,
  pub(crate) bank_id: i64,

  pub(crate) reserve_before: i64,
  pub(crate) reserve_after: i64,
}
impl AuditTransaction {
  pub(crate) async fn create<'e, E>(
    exec: E,

    transaction_id: i64,
    security_id: String,
    bank_id: i64,

    reserve_before: i64,
    reserve_after: i64,
  ) -> Result<Self, DatabaseError>
  where
    E: sqlx::Executor<'e, Database = sqlx::Sqlite>, {
    return sqlx::query!(
      "INSERT INTO audit_transactions(transaction_id, security_id, bank_id, reserve_before, reserve_after) VALUES (?, ?, ?, ?, ?) RETURNING *;",
      transaction_id,
      security_id,
      bank_id,
      reserve_before,
      reserve_after,
    ).fetch_one(exec).await.map(|r| Self {
      transaction_id: r.transaction_id,
      security_id: r.security_id,
      bank_id: r.bank_id,
      reserve_before: r.reserve_before,
      reserve_after: r.reserve_after,
    }).map_err(Into::into);
  }
}
impl AuditTransaction {
  pub(crate) fn write_capnp<'a>(self, mut b: schema_capnp::audit_transaction::Builder<'a>) {
    b.set_transaction_id(self.transaction_id);
    b.set_security_id(self.security_id);
    b.set_bank_id(self.bank_id);

    b.set_reserve_before(self.reserve_before);
    b.set_reserve_after(self.reserve_after);
  }
}
