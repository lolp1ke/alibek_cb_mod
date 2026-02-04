-- Add down migration script here
DROP TABLE IF EXISTS fees;

DROP TABLE IF EXISTS audit_transactions;

DROP TABLE IF EXISTS swap_transactions;

DROP TABLE IF EXISTS transactions;

DROP TABLE IF EXISTS trade_pairs;

DROP TABLE IF EXISTS bank_securities;

DROP TABLE IF EXISTS bank_authorities;

DROP TABLE IF EXISTS banks;