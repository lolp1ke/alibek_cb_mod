@0xe30b40f754a1ff9c;
using Java = import "/capnp/java.capnp";
$Java.package("capnp.schema");
$Java.outerClassname("Schema");

struct Bank {
  id @0 :Int64;
  name @1 :Text;
  ownerId @2 :Text;
  createdAt @3 :Int64;
}

struct BankAuthority {
  bankId @0 :Int64;
  userId @1 :Text;
}

struct BankSecurity {
  id @0 :Text;
  bankId @1 :Int64;

  createdAt @2 :Int64;
}

struct TradePair {
  id @0 :Int64;
  bankId @1 :Int64;

  xId @2 :Text;
  yId @3 :Text;

  xReserve @4 :Int64;
  yReserve @5 :Int64;

  buyFee @6 :Int64;
  sellFee @7 :Int64;
}

struct Transaction {
  id @0 :Int64;
  bankId @1 :Int64;
  customerId @2 :Text;

  notes @3 :Text;

  submittedBy @4 :Text;
  status @5 :Text;
  source @6 :Text;
  txHash @7 :Text;

  createdAt @8 :Int64;
}

struct SwapTransaction {
  transactionId @0 :Int64;
  tradePairId @1 :Int64;

  xDelta @2 :Int64;
  yDelta @3 :Int64;
}

struct AuditTransaction {
  transactionId @0 :Int64;
  securityId @1 :Text;
  bankId @2 :Int64;

  reserveBefore @3 :Int64;
  reserveAfter @4 :Int64;
}

struct Fee {
  id @0 :Int64;
  transactionId @1 :Int64;
  bankId @2 :Int64;

  feeType @3 :Text;
  feeAmount @4 :Int64;
  feeSecurityId @5 :Text;
  notes @6 :Text;
}

struct SwapTransactionReport {
  transaction @0 :Transaction;
  swap @1 :SwapTransaction;
  
  auditX @2 :AuditTransaction;
  auditY @3 :AuditTransaction;

  fee @4 :Fee;
}

struct LiquidityTransactionReport {
  transaction @0 :Transaction;

  tradePair @1 :TradePair;
  updatedTradePair @2 :TradePair;

  auditX @3 :AuditTransaction; 
  auditY @4 :AuditTransaction; 
}

struct PriceCheckReport {
  bank @0 :Bank;
  tradePair @1 :TradePair;

  buyPrice @2 :Int64;
  buyFee @3 :Int64;
  sellPrice @4 :Int64;
  sellFee @5 :Int64;
}
