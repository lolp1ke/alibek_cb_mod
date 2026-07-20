use std::{
  ffi::{CStr, c_char},
  mem,
  path::{Path, PathBuf},
  ptr,
  sync::{Arc, LazyLock},
};

use actix_files::Files;
use actix_web::{App, HttpServer};
use capnp::{message, serialize};
use sqlx::migrate::Migrator;
use tokio::runtime::Runtime;

use crate::{
  DB,
  error::{Error, MathError},
  models::{
    AuditTransaction, Bank, BankAuthority, BankSecurity, Fee, SwapTransaction, TradePair,
    Transaction,
  },
  pool,
  schema_capnp::{self},
};

static RT: LazyLock<Runtime> = LazyLock::new(|| {
  return tokio::runtime::Builder::new_multi_thread()
    .enable_all()
    .worker_threads(2)
    .build()
    .expect("Failed to create");
});

#[unsafe(no_mangle)]
pub extern "C" fn connect_sqlite() {
  RT.spawn(async {
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
      .max_connections(1)
      .connect(env!("DATABASE_URL"))
      .await
      .expect("Failed to connect to a DB");

    sqlx::query("PRAGMA foreign_keys = ON;")
      .execute(&pool)
      .await
      .unwrap();
    sqlx::query("PRAGMA journal_mode = WAL;")
      .execute(&pool)
      .await
      .unwrap();
    sqlx::query("PRAGMA synchronous = NORMAL;")
      .execute(&pool)
      .await
      .unwrap();

    // DB.set(Some(pool)).expect("Failed to set sqlite db");
  });
}
#[unsafe(no_mangle)]
pub extern "C" fn init_db(path: *const c_char) -> bool {
  let path = to_opt_string(path);
  let Some(path) = path else {
    return false;
  };
  if let Some(parent) = Path::new(&path).parent() {
    std::fs::create_dir_all(parent).ok();
  };
  let pool = RT.block_on(async {
    sqlx::sqlite::SqlitePoolOptions::new()
      .max_connections(1)
      .connect_with(
        sqlx::sqlite::SqliteConnectOptions::new()
          .filename(&path)
          .create_if_missing(true),
      )
      .await
  });

  match pool {
    Ok(p) => {
      {
        let mut db = DB.lock().unwrap();
        *db = Some(Arc::new(p));
      }
      sqlx::migrate!();
      RT.block_on(async {
        sqlx::migrate!().run(&*crate::pool()).await.unwrap();
      });
      return true;
    }
    Err(err) => {
      eprintln!("{}", err);
      return false;
    }
  };
}
#[unsafe(no_mangle)]
pub extern "C" fn shutdown_db() {
  let mut db = DB.lock().unwrap();
  *db = None;
}
#[unsafe(no_mangle)]
pub extern "C" fn start_webserver() {
  RT.spawn(async {
    let static_path = PathBuf::from(format!(
      "{}/../build/resources/main/web",
      env!("CARGO_MANIFEST_DIR")
    ));

    let addr = ("127.0.0.1", 8000);

    HttpServer::new(move || {
      return App::new()
        .service(Files::new("/web", &static_path).index_file("index.html"))
        .configure(crate::routes::root);
    })
    .bind(addr)
    .expect("Failed to bind server")
    .run()
    .await
    .expect("Failed to start server");
  });
}

#[unsafe(no_mangle)]
pub extern "C" fn free_buffer(ptr: *mut u8, len: usize) {
  drop(unsafe { Vec::from_raw_parts(ptr, len, len) });
}

#[unsafe(no_mangle)]
pub extern "C" fn create_bank(
  out_len: *mut usize,
  bank_name: *const c_char,
  owner_id: *const c_char,
) -> *mut u8 {
  let bank_name = to_string(bank_name);
  let owner_id = to_string(owner_id);
  let bank = RT.block_on(async { Bank::create(&*pool(), bank_name, owner_id).await });
  let Ok(bank) = bank else {
    return ptr::null_mut();
  };

  return capnp_builder(out_len, |message| {
    let mut b = message.init_root::<schema_capnp::bank::Builder>();

    b.set_id(bank.id);
    b.set_name(bank.name);
    b.set_owner_id(bank.owner_id);
  });
}

#[unsafe(no_mangle)]
pub extern "C" fn create_bank_authority(
  out_len: *mut usize,
  bank_id: i64,
  user_id: *const c_char,
) -> *mut u8 {
  let user_id = to_string(user_id);

  let Ok(bank_authority) =
    RT.block_on(async { BankAuthority::create(&*pool(), bank_id, user_id).await })
  else {
    eprintln!("failed to create bank authority.");
    return ptr::null_mut();
  };

  return capnp_builder(out_len, |message| {
    let mut root = message.init_root::<schema_capnp::bank_authority::Builder>();

    root.set_bank_id(bank_authority.bank_id);
    root.set_user_id(bank_authority.user_id);
  });
}
#[unsafe(no_mangle)]
pub extern "C" fn is_authorized(bank_id: i64, user_id: *const c_char) -> bool {
  let user_id = to_string(user_id);

  let Ok(is_authorized) =
    RT.block_on(async { BankAuthority::is_authorized(&*pool(), bank_id, user_id).await })
  else {
    return false;
  };

  return is_authorized;
}

#[unsafe(no_mangle)]
pub extern "C" fn get_banks(out_len: *mut usize) -> *mut u8 {
  let banks = RT.block_on(async { Bank::get_all(&*pool()).await });
  let Ok(banks) = banks else {
    return ptr::null_mut();
  };

  return capnp_builder(out_len, |message| {
    let mut root = message
      .initn_root::<capnp::struct_list::Builder<schema_capnp::bank::Owned>>(banks.len() as u32);

    for (idx, bank) in banks.into_iter().enumerate() {
      let mut b = root.reborrow().get(idx as u32);

      b.set_id(bank.id);
      b.set_name(bank.name);
      b.set_owner_id(bank.owner_id);
    }
  });
}
#[unsafe(no_mangle)]
pub extern "C" fn get_bank_by_id(out_len: *mut usize, id: i64) -> *mut u8 {
  let bank = RT.block_on(async { Bank::get_by_id(&&*pool(), id).await });
  let Ok(bank) = bank else {
    return ptr::null_mut();
  };

  return capnp_builder(out_len, |message| {
    let mut b = message.init_root::<schema_capnp::bank::Builder>();

    b.set_id(bank.id);
    b.set_name(bank.name);
    b.set_owner_id(bank.owner_id);
  });
}
#[unsafe(no_mangle)]
pub extern "C" fn get_bank_by_name(out_len: *mut usize, bank_name: *const c_char) -> *mut u8 {
  let bank_name = to_string(bank_name);
  let bank = RT.block_on(async { Bank::get_by_name(&*pool(), bank_name).await });
  let Ok(bank) = bank else {
    return ptr::null_mut();
  };

  return capnp_builder(out_len, |message| {
    let mut b = message.init_root::<schema_capnp::bank::Builder>();

    b.set_id(bank.id);
    b.set_name(bank.name);
    b.set_owner_id(bank.owner_id);
  });
}

#[unsafe(no_mangle)]
pub extern "C" fn create_bank_security(
  out_len: *mut usize,
  id: *const c_char,
  bank_id: i64,
) -> *mut u8 {
  let id = to_string(id);
  let security = RT.block_on(async { BankSecurity::create(&*pool(), id, bank_id).await });
  // println!("{:?}", security);
  let Ok(security) = security else {
    return ptr::null_mut();
  };

  return capnp_builder(out_len, |message| {
    let mut b = message.init_root::<schema_capnp::bank_security::Builder>();

    b.set_id(security.id);
    b.set_bank_id(security.bank_id);
  });
}
#[unsafe(no_mangle)]
pub extern "C" fn get_bank_securities(out_len: *mut usize) -> *mut u8 {
  let securities = RT.block_on(async { BankSecurity::get_all(&*pool()).await });
  let Ok(securities) = securities else {
    return ptr::null_mut();
  };
  return capnp_builder(out_len, |message| {
    let mut root = message
      .initn_root::<capnp::struct_list::Builder<schema_capnp::bank_security::Owned>>(
        securities.len() as u32,
      );

    for (idx, security) in securities.into_iter().enumerate() {
      let mut b = root.reborrow().get(idx as u32);

      b.set_id(security.id);
      b.set_bank_id(security.bank_id);
      b.set_created_at(security.created_at.timestamp());
    }
  });
}
#[unsafe(no_mangle)]
pub extern "C" fn get_bank_securities_by_bank_id(out_len: *mut usize, bank_id: i64) -> *mut u8 {
  let securities = RT.block_on(async { BankSecurity::get_by_bank_id(&*pool(), bank_id).await });
  let Ok(securities) = securities else {
    return ptr::null_mut();
  };
  return capnp_builder(out_len, |message| {
    let mut root = message
      .initn_root::<capnp::struct_list::Builder<schema_capnp::bank_security::Owned>>(
        securities.len() as u32,
      );

    for (idx, security) in securities.into_iter().enumerate() {
      let mut b = root.reborrow().get(idx as u32);

      b.set_id(security.id);
      b.set_bank_id(security.bank_id);
      b.set_created_at(security.created_at.timestamp());
    }
  });
}

#[unsafe(no_mangle)]
pub extern "C" fn create_trade_pair(
  out_len: *mut usize,
  bank_id: i64,
  x_id: *const c_char,
  y_id: *const c_char,
  x_reserve: i64,
  y_reserve: i64,
  buy_fee: i64,
  sell_fee: i64,
) -> *mut u8 {
  let x_id = to_string(x_id);
  let y_id = to_string(y_id);
  if x_id.contains('-') || y_id.contains('-') {
    eprintln!("security ids cannot containt `-` symbol.");
    return ptr::null_mut();
  }

  let trade_pair = RT.block_on(async {
    TradePair::create(
      &*pool(),
      bank_id,
      x_id,
      y_id,
      x_reserve,
      y_reserve,
      buy_fee,
      sell_fee,
    )
    .await
  });
  let Ok(trade_pair) = trade_pair else {
    return ptr::null_mut();
  };

  return capnp_builder(out_len, |message| {
    let mut b = message.init_root::<schema_capnp::trade_pair::Builder>();

    b.set_id(trade_pair.id);
    b.set_bank_id(trade_pair.bank_id);
    b.set_x_id(trade_pair.x_id);
    b.set_y_id(trade_pair.y_id);
    b.set_x_reserve(trade_pair.x_reserve);
    b.set_y_reserve(trade_pair.y_reserve);
    b.set_buy_fee(trade_pair.buy_fee);
    b.set_sell_fee(trade_pair.sell_fee);
  });
}
#[unsafe(no_mangle)]
pub extern "C" fn get_trade_pairs(out_len: *mut usize) -> *mut u8 {
  let trade_pairs = RT.block_on(async { TradePair::get_all(&*pool()).await });
  let Ok(trade_pairs) = trade_pairs else {
    return ptr::null_mut();
  };

  return capnp_builder(out_len, |message| {
    let mut root = message
      .initn_root::<capnp::struct_list::Builder<schema_capnp::trade_pair::Owned>>(
        trade_pairs.len() as u32,
      );

    for (idx, trade_pair) in trade_pairs.into_iter().enumerate() {
      let mut b = root.reborrow().get(idx as u32);

      b.set_id(trade_pair.bank_id);
      b.set_bank_id(trade_pair.bank_id);
      b.set_x_id(trade_pair.x_id);
      b.set_y_id(trade_pair.y_id);
      b.set_x_reserve(trade_pair.x_reserve);
      b.set_y_reserve(trade_pair.y_reserve);
      b.set_buy_fee(trade_pair.buy_fee);
      b.set_sell_fee(trade_pair.sell_fee);
    }
  });
}
#[unsafe(no_mangle)]
pub extern "C" fn get_trade_pairs_by_bank_id(out_len: *mut usize, bank_id: i64) -> *mut u8 {
  let trade_pairs =
    RT.block_on(async { TradePair::get_trade_pairs_by_bank_id(&*pool(), bank_id).await });
  let Ok(trade_pairs) = trade_pairs else {
    return ptr::null_mut();
  };

  return capnp_builder(out_len, |message| {
    let mut root = message
      .initn_root::<capnp::struct_list::Builder<schema_capnp::trade_pair::Owned>>(
        trade_pairs.len() as u32,
      );

    for (idx, trade_pair) in trade_pairs.into_iter().enumerate() {
      let mut b = root.reborrow().get(idx as u32);

      b.set_id(trade_pair.bank_id);
      b.set_bank_id(trade_pair.bank_id);
      b.set_x_id(trade_pair.x_id);
      b.set_y_id(trade_pair.y_id);
      b.set_x_reserve(trade_pair.x_reserve);
      b.set_y_reserve(trade_pair.y_reserve);
      b.set_buy_fee(trade_pair.buy_fee);
      b.set_sell_fee(trade_pair.sell_fee);
    }
  });
}

#[unsafe(no_mangle)]
pub extern "C" fn create_swap_transaction(
  out_len: *mut usize,

  bank_id: i64,
  customer_id: *const c_char,

  notes: *const c_char,

  submitted_by: *const c_char,
  source: *const c_char,

  tx_type: *const c_char,
  pair: *const c_char,
  delta: i64,

  fee_notes: *const c_char,
) -> *mut u8 {
  let customer_id = to_string(customer_id);
  let notes = to_opt_string(notes);
  let submitted_by = to_string(submitted_by);
  let source = to_string(source);

  let tx_type = to_string(tx_type);
  let pair = to_string(pair);

  let fee_notes = to_opt_string(fee_notes);

  let Some((x_id, y_id)) = pair.split_once('-') else {
    eprintln!("failed to split securities");
    return ptr::null_mut();
  };

  let Ok((transaction, swap, audit_x, audit_y, fee)) = RT.block_on(async {
    let mut tx = pool().begin().await?;
    let transaction =
      Transaction::create(&mut *tx, bank_id, customer_id, notes, submitted_by, source).await?;
    let trade_pair =
      TradePair::get_trade_pair_by_pair(&mut *tx, bank_id, x_id.to_string(), y_id.to_string())
        .await?;

    let (x_delta, y_delta, fee, new_reserves) = match tx_type.as_str() {
      "buy" => {
        let (total_price, fee) = trade_pair.price_to_buy(delta as u64)?;

        (
          delta,
          -(TryInto::<i64>::try_into(total_price).map_err(|_| MathError::Downcast)?),
          fee,
          trade_pair.reserve_after_buy(delta as u64)?,
        )
      }
      "sell" => {
        let (total_price, fee) = trade_pair.price_to_sell(delta as u64)?;

        (
          -delta,
          TryInto::<i64>::try_into(total_price - fee).map_err(|_| MathError::Downcast)?,
          fee,
          trade_pair.reserve_after_sell(delta as u64)?,
        )
      }

      _ => return Err(Error::InvalidInput)?,
    };

    let swap_transaction =
      SwapTransaction::create(&mut *tx, transaction.id, trade_pair.id, x_delta, y_delta).await?;
    let fee = Fee::create(
      &mut *tx,
      transaction.id,
      bank_id,
      "swap".to_string(),
      fee as i64,
      y_id.to_string(),
      fee_notes,
    )
    .await?;
    let updated_trade_pair = TradePair::update_reserves(
      &mut *tx,
      new_reserves.0,
      new_reserves.1,
      trade_pair.id,
      trade_pair.x_id,
      trade_pair.y_id,
    )
    .await?;
    let audit_transaction_for_x = AuditTransaction::create(
      &mut *tx,
      transaction.id,
      updated_trade_pair.x_id,
      transaction.bank_id,
      trade_pair.x_reserve,
      updated_trade_pair.x_reserve,
    )
    .await?;
    let audit_transaction_for_y = AuditTransaction::create(
      &mut *tx,
      transaction.id,
      updated_trade_pair.y_id,
      transaction.bank_id,
      trade_pair.y_reserve,
      updated_trade_pair.y_reserve,
    )
    .await?;

    tx.commit().await?;
    return Ok::<_, Error>((
      transaction,
      swap_transaction,
      audit_transaction_for_x,
      audit_transaction_for_y,
      fee,
    ));
  }) else {
    eprintln!("failed to do thingy");
    return ptr::null_mut();
  };

  return capnp_builder(out_len, |message| {
    let mut report = message.init_root::<schema_capnp::swap_transaction_report::Builder>();

    let b_transaction = report.reborrow().init_transaction();
    transaction.write_capnp(b_transaction);
    let b_swap = report.reborrow().init_swap();
    swap.write_capnp(b_swap);

    let b_audit_x = report.reborrow().init_audit_x();
    audit_x.write_capnp(b_audit_x);
    let b_audit_y = report.reborrow().init_audit_y();
    audit_y.write_capnp(b_audit_y);

    let b_fee = report.reborrow().init_fee();
    fee.write_capnp(b_fee);
  });
}
#[unsafe(no_mangle)]
pub extern "C" fn liquidity_transaction(
  out_len: *mut usize,

  bank_id: i64,
  customer_id: *const c_char,

  notes: *const c_char,

  submitted_by: *const c_char,
  source: *const c_char,

  tx_type: *const c_char,
  pair: *const c_char,
  x_delta: i64,
  y_delta: i64,
) -> *mut u8 {
  if x_delta <= 0 || y_delta <= 0 {
    eprintln!("Liquidity transactions must have positive deltas");
    return ptr::null_mut();
  }
  let customer_id = to_string(customer_id);
  let notes = to_opt_string(notes);
  let submitted_by = to_string(submitted_by);
  let source = to_string(source);
  let tx_type = to_string(tx_type);
  let pair = to_string(pair);

  let Some((x_id, y_id)) = pair.split_once('-') else {
    eprintln!("failed to split securities");
    return ptr::null_mut();
  };

  let Ok((transaction, trade_pair, updated_traid_pair, audit_x, audit_y)) = RT.block_on(async {
    let mut tx = pool().begin().await?;
    let transaction =
      Transaction::create(&mut *tx, bank_id, customer_id, notes, submitted_by, source).await?;
    let trade_pair =
      TradePair::get_trade_pair_by_pair(&mut *tx, bank_id, x_id.to_string(), y_id.to_string())
        .await?;

    let (trade_pair, updated_trade_pair, audit_x, audit_y) = match tx_type.as_str() {
      "add" => {
        let k_x = (x_delta as u128)
          .checked_mul(trade_pair.y_reserve as u128)
          .ok_or_else(|| MathError::Overflow)?;
        let k_y = (y_delta as u128)
          .checked_mul(trade_pair.x_reserve as u128)
          .ok_or_else(|| MathError::Overflow)?;

        if k_x != k_y {
          eprintln!(
            "x_delta * y_reserve = {}; y_delta * x_reserve = {}",
            k_x, k_y
          );
          return Err(Error::InvalidInput);
        };

        let new_x = trade_pair
          .x_reserve
          .checked_add(x_delta)
          .ok_or_else(|| MathError::Overflow)?;
        let new_y = trade_pair
          .y_reserve
          .checked_add(y_delta)
          .ok_or_else(|| MathError::Overflow)?;

        let updated_trade_pair = TradePair::update_reserves(
          &mut *tx,
          new_x,
          new_y,
          trade_pair.id,
          trade_pair.x_id.clone(),
          trade_pair.y_id.clone(),
        )
        .await?;
        let audit_x = AuditTransaction::create(
          &mut *tx,
          transaction.id,
          trade_pair.x_id.clone(),
          bank_id,
          trade_pair.x_reserve,
          updated_trade_pair.x_reserve,
        )
        .await?;
        let audit_y = AuditTransaction::create(
          &mut *tx,
          transaction.id,
          trade_pair.y_id.clone(),
          bank_id,
          trade_pair.y_reserve,
          updated_trade_pair.y_reserve,
        )
        .await?;

        (trade_pair, updated_trade_pair, audit_x, audit_y)
      }
      "remove" => return Err(Error::InvalidInput),

      _ => return Err(Error::InvalidInput),
    };

    tx.commit().await?;
    return Ok::<_, Error>((
      transaction,
      trade_pair,
      updated_trade_pair,
      audit_x,
      audit_y,
    ));
  }) else {
    eprintln!("failed to do a thingy");
    return ptr::null_mut();
  };

  return capnp_builder(out_len, |message| {
    let mut report = message.init_root::<schema_capnp::liquidity_transaction_report::Builder>();

    let b_transaction = report.reborrow().init_transaction();
    transaction.write_capnp(b_transaction);

    let b_trade_pair = report.reborrow().init_trade_pair();
    trade_pair.write_capnp(b_trade_pair);
    let b_updated_trade_pair = report.reborrow().init_updated_trade_pair();
    updated_traid_pair.write_capnp(b_updated_trade_pair);

    let b_audit_x = report.reborrow().init_audit_x();
    audit_x.write_capnp(b_audit_x);
    let b_audit_y = report.reborrow().init_audit_y();
    audit_y.write_capnp(b_audit_y);
  });
}

#[unsafe(no_mangle)]
pub extern "C" fn price_check(
  out_len: *mut usize,
  bank_id: i64,
  pair: *const c_char,
  delta: i64,
) -> *mut u8 {
  if delta < 0 {
    eprintln!("delta must be positive");
    return ptr::null_mut();
  }

  let pair = to_string(pair);
  let Some((x_id, y_id)) = pair.split_once('-') else {
    eprintln!("failed to split securities");
    return ptr::null_mut();
  };

  let bank = RT.block_on(async { Bank::get_by_id(&&*pool(), bank_id).await });
  let Ok(bank) = bank else {
    return ptr::null_mut();
  };

  let trade_pair = RT.block_on(async {
    TradePair::get_trade_pair_by_pair(&*pool(), bank.id, x_id.to_string(), y_id.to_string()).await
  });
  let Ok(trade_pair) = trade_pair else {
    return ptr::null_mut();
  };

  let Ok((buy_price, buy_fee)) = trade_pair.price_to_buy(delta as u64) else {
    eprintln!("failed to calculate buy price");
    return ptr::null_mut();
  };
  let Ok((sell_price, sell_fee)) = trade_pair.price_to_sell(delta as u64) else {
    eprintln!("failed to calculate sell price");
    return ptr::null_mut();
  };

  let (Ok(buy_price), Ok(buy_fee)) = (buy_price.try_into(), buy_fee.try_into()) else {
    eprintln!("failed to convert buy price");
    return ptr::null_mut();
  };
  let (Ok(sell_price), Ok(sell_fee)) = (sell_price.try_into(), sell_fee.try_into()) else {
    eprintln!("failed to convert sell price");
    return ptr::null_mut();
  };

  return capnp_builder(out_len, |message| {
    let mut root = message.init_root::<schema_capnp::price_check_report::Builder>();

    let b_bank = root.reborrow().init_bank();
    bank.write_capnp(b_bank);

    let b_trade_pair = root.reborrow().init_trade_pair();
    trade_pair.write_capnp(b_trade_pair);

    root.set_buy_price(buy_price);
    root.set_buy_fee(buy_fee);

    root.set_sell_price(sell_price);
    root.set_sell_fee(sell_fee);
  });
}

fn capnp_builder<F>(out_len: *mut usize, f: F) -> *mut u8
where
  F: FnOnce(&mut message::Builder<message::HeapAllocator>), {
  let mut message = message::Builder::new_default();
  f(&mut message);

  let mut buf = Vec::new();
  if let Err(_) = serialize::write_message(&mut buf, &message) {
    return ptr::null_mut();
  };

  unsafe {
    *out_len = buf.len();
  };
  let ptr = buf.as_mut_ptr();
  mem::forget(buf);
  return ptr;
}
fn to_string(c_char_ptr: *const c_char) -> String {
  return unsafe { CStr::from_ptr(c_char_ptr) }
    .to_string_lossy()
    .to_string();
}
fn to_opt_string(c_char_ptr: *const c_char) -> Option<String> {
  if c_char_ptr.is_null() {
    return None;
  } else {
    return unsafe { Some(CStr::from_ptr(c_char_ptr).to_string_lossy().to_string()) };
  };
}

#[cfg(test)]
mod test {
  use super::*;
  #[test]
  fn create_swap_transaction() {
    connect_sqlite();

    let out_len = ptr::from_mut(&mut 0);
    let customer_id = c"baf6de3a-5bd7-32fc-ab9f-e6b63b25393f";
    let source = c"command";
    let tx_type = c"buy";
    let pair = c"netherite-fiat";

    super::create_swap_transaction(
      out_len,
      1,
      customer_id.as_ptr(),
      ptr::null(),
      customer_id.as_ptr(),
      source.as_ptr(),
      tx_type.as_ptr(),
      pair.as_ptr(),
      10,
      ptr::null(),
    );
  }

  #[test]
  fn liquidity_transaction() {
    connect_sqlite();

    let out_len = ptr::from_mut(&mut 0);
    let customer_id = c"baf6de3a-5bd7-32fc-ab9f-e6b63b25393f";
    let source = c"command";
    let tx_type = c"add";
    let pair = c"netherite-fiat";

    super::liquidity_transaction(
      out_len,
      1,
      customer_id.as_ptr(),
      ptr::null(),
      customer_id.as_ptr(),
      source.as_ptr(),
      tx_type.as_ptr(),
      pair.as_ptr(),
      1,
      98,
    );
  }
}
