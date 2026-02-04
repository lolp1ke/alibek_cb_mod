-- Add up migration script here
CREATE TABLE IF NOT EXISTS banks(
  id INTEGER PRIMARY KEY,
  name VARCHAR(255) NOT NULL,
  owner_id CHAR(36) NOT NULL,
  --
  created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  --
  UNIQUE (name)
);

CREATE TABLE IF NOT EXISTS bank_authorities(
  bank_id INTEGER NOT NULL,
  user_id CHAR(36) NOT NULL,
  --
  PRIMARY KEY (bank_id, user_id),
  FOREIGN KEY (bank_id) REFERENCES banks(id)
);

CREATE TABLE IF NOT EXISTS bank_securities(
  id VARCHAR(255) NOT NULL,
  bank_id INTEGER NOT NULL,
  --
  created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  --
  PRIMARY KEY (id, bank_id),
  FOREIGN KEY (bank_id) REFERENCES banks(id)
);

CREATE TABLE IF NOT EXISTS trade_pairs(
  id INTEGER PRIMARY KEY,
  bank_id INTEGER NOT NULL,
  --
  x_id VARCHAR(255) NOT NULL,
  y_id VARCHAR(255) NOT NULL,
  --
  x_reserve BIGINT NOT NULL,
  y_reserve BIGINT NOT NULL,
  --
  buy_fee BIGINT NOT NULL,
  sell_fee BIGINT NOT NULL,
  --
  FOREIGN KEY (bank_id) REFERENCES banks(id),
  FOREIGN KEY (x_id, bank_id) REFERENCES bank_securities(id, bank_id),
  FOREIGN KEY (y_id, bank_id) REFERENCES bank_securities(id, bank_id),
  --
  CHECK (x_id != y_id),
  CHECK (x_reserve > 0),
  CHECK (y_reserve > 0),
  CHECK (buy_fee >= 0),
  CHECK (sell_fee >= 0),
  --
  UNIQUE (bank_id, x_id, y_id)
);

CREATE TABLE IF NOT EXISTS transactions(
  id INTEGER PRIMARY KEY,
  bank_id INTEGER NOT NULL,
  customer_id CHAR(36) NOT NULL,
  --
  notes TEXT NULL,
  --
  submitted_by CHAR(36) NOT NULL,
  status VARCHAR(255) NOT NULL DEFAULT "pending",
  source VARCHAR(255) NOT NULL DEFAULT "command",
  tx_hash CHAR(64) NOT NULL,
  --
  created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
  --
  FOREIGN KEY (bank_id) REFERENCES banks(id),
  --
  CHECK (source IN ("command", "forced")),
  CHECK (
    status IN ("pending", "executed", "cancelled", "failed")
  ),
  --
  UNIQUE (tx_hash)
);

CREATE TABLE IF NOT EXISTS swap_transactions(
  transaction_id INTEGER PRIMARY KEY,
  trade_pair_id INTEGER NOT NULL,
  --
  x_delta BIGINT NOT NULL,
  y_delta BIGINT NOT NULL,
  --
  FOREIGN KEY (transaction_id) REFERENCES transactions(id),
  FOREIGN KEY (trade_pair_id) REFERENCES trade_pairs(id)
);

CREATE TABLE IF NOT EXISTS audit_transactions(
  transaction_id INTEGER NOT NULL,
  security_id VARCHAR(255) NOT NULL,
  bank_id INTEGER NOT NULL,
  --
  reserve_before BIGINT NOT NULL,
  reserve_after BIGINT NOT NULL,
  --
  PRIMARY KEY (transaction_id, security_id),
  FOREIGN KEY (transaction_id) REFERENCES transactions(id),
  FOREIGN KEY (security_id, bank_id) REFERENCES bank_securities(id, bank_id)
);

CREATE TABLE IF NOT EXISTS fees(
  id INTEGER PRIMARY KEY,
  transaction_id INTEGER NOT NULL,
  bank_id INTEGER NOT NULL,
  --
  fee_type VARCHAR(255) NOT NULL,
  fee_amount BIGINT NOT NULL,
  fee_security_id VARCHAR(255) NOT NULL,
  notes TEXT NULL,
  --
  FOREIGN KEY (transaction_id) REFERENCES transactions(id),
  FOREIGN KEY (fee_security_id, bank_id) REFERENCES bank_securities(id, bank_id),
  --
  CHECK (fee_type IN ("swap", "service", "other")),
  CHECK (fee_amount >= 0)
);