use crate::{
  error::{DatabaseError, Error, MathError},
  schema_capnp,
};

#[cfg_attr(debug_assertions, derive(Debug))]
pub(crate) struct TradePair {
  pub(crate) id: i64,
  pub(crate) bank_id: i64,

  pub(crate) x_id: String,
  pub(crate) y_id: String,

  pub(crate) x_reserve: i64,
  pub(crate) y_reserve: i64,

  pub(crate) buy_fee: i64,
  pub(crate) sell_fee: i64,
}
impl TradePair {
  pub(crate) async fn create(
    pool: &sqlx::SqlitePool,

    bank_id: i64,

    x_id: String,
    y_id: String,

    x_reserve: i64,
    y_reserve: i64,

    buy_fee: i64,
    sell_fee: i64,
  ) -> Result<Self, DatabaseError> {
    return sqlx::query!(
      "INSERT INTO trade_pairs(bank_id, x_id, y_id, x_reserve, y_reserve, buy_fee, sell_fee) VALUES (?, ?, ?, ?, ?, ?, ?) RETURNING *;",
      bank_id,


      x_id,
      y_id,

      x_reserve,
      y_reserve,

      buy_fee,
      sell_fee,
    ).fetch_one(pool)
    .await
    .map(|r| Ok(Self {
      id: r.id.ok_or_else(|| DatabaseError::Idk)?,
      bank_id: r.bank_id,

      x_id: r.x_id,
      y_id: r.y_id,

      x_reserve: r.x_reserve,
      y_reserve: r.y_reserve,

      buy_fee: r.buy_fee,
      sell_fee: r.sell_fee
    }))?;
  }

  pub(crate) async fn get_all<'e, E>(exec: E) -> Result<Vec<Self>, DatabaseError>
  where
    E: sqlx::Executor<'e, Database = sqlx::Sqlite>, {
    return Ok(
      sqlx::query!("SELECT * FROM trade_pairs;")
        .fetch_all(exec)
        .await?
        .into_iter()
        .map(|r| Self {
          id: r.id,
          bank_id: r.bank_id,
          x_id: r.x_id,
          y_id: r.y_id,
          x_reserve: r.x_reserve,
          y_reserve: r.y_reserve,
          buy_fee: r.buy_fee,
          sell_fee: r.sell_fee,
        })
        .collect(),
    );
  }
  pub(crate) async fn get_trade_pairs_by_bank_id<'e, E>(
    exec: E,
    bank_id: i64,
  ) -> Result<Vec<Self>, DatabaseError>
  where
    E: sqlx::Executor<'e, Database = sqlx::Sqlite>, {
    return Ok(
      sqlx::query!(
        "SELECT * FROM trade_pairs WHERE trade_pairs.bank_id = ?;",
        bank_id
      )
      .fetch_all(exec)
      .await?
      .into_iter()
      .flat_map(|r| {
        Ok::<Self, DatabaseError>(Self {
          id: r.id.ok_or_else(|| DatabaseError::Idk)?,
          bank_id: r.bank_id,

          x_id: r.x_id,
          y_id: r.y_id,

          x_reserve: r.x_reserve,
          y_reserve: r.y_reserve,

          buy_fee: r.buy_fee,
          sell_fee: r.sell_fee,
        })
      })
      .collect(),
    );
  }
  pub(crate) async fn get_trade_pair_by_pair<'e, E>(
    exec: E,
    bank_id: i64,
    x_id: String,
    y_id: String,
  ) -> Result<Self, DatabaseError>
  where
    E: sqlx::Executor<'e, Database = sqlx::Sqlite>, {
    return sqlx::query!(
      "SELECT * FROM trade_pairs WHERE trade_pairs.bank_id = ? AND trade_pairs.x_id = ? AND trade_pairs.y_id = ?;",
      bank_id,
      x_id,
      y_id,
    )
    .fetch_one(exec)
    .await
    .map(|r| Ok(Self {
      id: r.id.ok_or_else(|| DatabaseError::Idk)?,
      bank_id: r.bank_id,
      x_id: r.x_id,
      y_id: r.y_id,
      x_reserve: r.x_reserve,
      y_reserve: r.y_reserve,
      buy_fee: r.buy_fee,
      sell_fee: r.sell_fee
    }))?;
  }

  pub(crate) async fn update_reserves<'e, E>(
    exec: E,
    new_x_reserve: i64,
    new_y_reserve: i64,
    trade_pair_id: i64,
    x_id: String,
    y_id: String,
  ) -> Result<Self, DatabaseError>
  where
    E: sqlx::Executor<'e, Database = sqlx::Sqlite>, {
    return sqlx::query!(
      "UPDATE trade_pairs SET x_reserve = ?, y_reserve = ? WHERE trade_pairs.id = ? AND trade_pairs.x_id = ? AND trade_pairs.y_id = ? RETURNING *;",
      new_x_reserve,
      new_y_reserve,
      trade_pair_id,
      x_id,
      y_id,
    )
    .fetch_one(exec)
    .await
    .map(|r| Self {
      id: r.id,
      bank_id: r.bank_id,
      x_id: r.x_id,
      y_id: r.y_id,
      x_reserve: r.x_reserve,
      y_reserve: r.y_reserve,
      buy_fee: r.buy_fee,
      sell_fee: r.sell_fee,
    }).map_err(Into::into);
  }
}

impl TradePair {
  pub(crate) fn price_to_buy(&self, delta: u64) -> Result<(u64, u64), Error> {
    if delta == 0 {
      return Err(Error::InvalidInput);
    };
    if self.x_reserve <= 0 || self.y_reserve <= 0 {
      return Err(Error::InvalidInput);
    };

    let new_x = (self.x_reserve as u128)
      .checked_sub(delta as u128)
      .ok_or_else(|| MathError::Underflow)?;

    let k = (self.x_reserve as u128)
      .checked_mul(self.y_reserve as u128)
      .ok_or_else(|| MathError::Overflow)?;

    let new_y = k.checked_div(new_x).ok_or_else(|| MathError::ZeroDiv)?;

    let price_raw = new_y
      .checked_sub(self.y_reserve as u128)
      .ok_or_else(|| MathError::Underflow)?;

    let fee = price_raw
      .checked_mul(self.buy_fee as u128)
      .ok_or_else(|| MathError::Overflow)?
      .checked_div(10000)
      .ok_or_else(|| MathError::ZeroDiv)?;

    let total_price = price_raw
      .checked_add(fee)
      .ok_or_else(|| MathError::Overflow)?;

    return Ok((
      total_price.try_into().map_err(|_| MathError::Downcast)?,
      fee.try_into().map_err(|_| MathError::Downcast)?,
    ));
  }
  pub(crate) fn reserve_after_buy(&self, delta: u64) -> Result<(i64, i64), Error> {
    let (total_price, _) = self.price_to_buy(delta)?;

    let new_x_reserve = self
      .x_reserve
      .checked_add(delta as i64)
      .ok_or_else(|| MathError::Overflow)?;
    let new_y_reserve = self
      .y_reserve
      .checked_sub(total_price as i64)
      .ok_or_else(|| MathError::Underflow)?;

    return Ok((new_x_reserve, new_y_reserve));
  }

  pub(crate) fn price_to_sell(&self, delta: u64) -> Result<(u64, u64), Error> {
    if delta == 0 {
      return Err(Error::InvalidInput);
    }
    if (self.x_reserve as u64) < delta {
      return Err(Error::InvalidInput);
    };
    if self.x_reserve <= 0 || self.y_reserve <= 0 {
      return Err(Error::InvalidInput);
    };

    let new_x = (self.x_reserve as u128)
      .checked_add(delta as u128)
      .ok_or_else(|| MathError::Overflow)?;

    let k = (self.x_reserve as u128)
      .checked_mul(self.y_reserve as u128)
      .ok_or_else(|| MathError::Overflow)?;

    let new_y = k.checked_div(new_x).ok_or_else(|| MathError::ZeroDiv)?;

    let price_raw = (self.y_reserve as u128)
      .checked_sub(new_y)
      .ok_or_else(|| MathError::Underflow)?;

    // fee reduces revenue
    let fee = price_raw
      .checked_mul(self.sell_fee as u128)
      .ok_or_else(|| MathError::Overflow)?
      .checked_div(10000)
      .ok_or_else(|| MathError::ZeroDiv)?;

    let revenue = price_raw
      .checked_sub(fee)
      .ok_or_else(|| MathError::Underflow)?;

    if revenue > self.y_reserve as u128 {
      return Err(Error::InvalidInput);
    }

    return Ok((
      revenue.try_into().map_err(|_| MathError::Downcast)?,
      fee.try_into().map_err(|_| MathError::Downcast)?,
    ));
  }
  pub(crate) fn reserve_after_sell(&self, delta: u64) -> Result<(i64, i64), Error> {
    let (revenue, _) = self.price_to_sell(delta)?;

    let new_x_reserve = self
      .x_reserve
      .checked_add(delta as i64)
      .ok_or_else(|| MathError::Overflow)?;
    let new_y_reserve = self
      .y_reserve
      .checked_sub(revenue as i64)
      .ok_or_else(|| MathError::Overflow)?;

    return Ok((new_x_reserve, new_y_reserve));
  }
}
impl TradePair {
  pub(crate) fn write_capnp<'a>(self, mut b: schema_capnp::trade_pair::Builder<'a>) {
    b.set_id(self.id);
    b.set_bank_id(self.bank_id);

    b.set_x_id(self.x_id);
    b.set_y_id(self.y_id);

    b.set_x_reserve(self.x_reserve);
    b.set_y_reserve(self.y_reserve);

    b.set_buy_fee(self.buy_fee);
    b.set_sell_fee(self.sell_fee);
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  pub fn buy_sell() {
    let pair = TradePair {
      id: 0,
      bank_id: 0,
      x_id: "netherite".to_string(),
      y_id: "fiat".to_string(),
      x_reserve: 100,
      y_reserve: 10_000,
      buy_fee: 100,
      sell_fee: 150,
    };

    eprintln!("sell(1) = {:?}", pair.price_to_sell(1));
    eprintln!("buy(80) = {:?}", pair.price_to_buy(80));

    let mut pair = TradePair {
      id: 0,
      bank_id: 0,
      x_id: "diamond".to_string(),
      y_id: "fiat".to_string(),
      x_reserve: 960,
      // y_reserve: 39360 / 4,
      y_reserve: 6840,
      buy_fee: 250,
      sell_fee: 300,
    };

    eprintln!("sell(1) = {:?}", pair.price_to_sell(700));
    eprintln!("buy(1) = {:?}", pair.price_to_buy(1));
  }
}
