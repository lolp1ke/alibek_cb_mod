use crate::{error::DatabaseError, schema_capnp};

#[cfg_attr(debug_assertions, derive(Debug))]
pub(crate) struct Fee {
  id: i64,
  transaction_id: i64,
  bank_id: i64,

  fee_type: String,
  fee_amount: i64,
  fee_security_id: String,
  notes: Option<String>,
}
impl Fee {
  pub(crate) async fn create<'e, E>(
    exec: E,
    transaction_id: i64,
    bank_id: i64,
    fee_type: String,
    fee_amount: i64,
    fee_security_id: String,
    notes: Option<String>,
  ) -> Result<Self, DatabaseError>
  where
    E: sqlx::Executor<'e, Database = sqlx::Sqlite>, {
    return sqlx::query!(
      "INSERT INTO fees(transaction_id, bank_id, fee_type, fee_amount, fee_security_id, notes) VALUES (?, ?, ?, ?, ?, ?) RETURNING *;",
      transaction_id,
      bank_id,
      fee_type,
      fee_amount,
      fee_security_id,
      notes,
    )
    .fetch_one(exec)
    .await
    .map(|r| Ok(Self {
      id: r.id.ok_or_else(|| DatabaseError::Idk)?,
      transaction_id: r.transaction_id,
      bank_id: r.bank_id,
      fee_type: r.fee_type,
      fee_amount: r.fee_amount,
      fee_security_id: r.fee_security_id,
      notes: r.notes,
    }))?;
  }
}
impl Fee {
  pub(crate) fn write_capnp<'a>(self, mut b: schema_capnp::fee::Builder<'a>) {
    b.set_id(self.bank_id);
    b.set_transaction_id(self.transaction_id);
    b.set_bank_id(self.bank_id);

    b.set_fee_type(self.fee_type);
    b.set_fee_amount(self.fee_amount);
    b.set_fee_security_id(self.fee_security_id);
    b.set_notes(self.notes.unwrap_or_default());
  }
}
