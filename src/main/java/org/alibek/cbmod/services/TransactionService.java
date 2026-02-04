package org.alibek.cbmod.services;

import org.alibek.cbmod.RustFFI;
import org.alibek.cbmod.utils.CapnpUtil;

import com.sun.jna.Pointer;
import com.sun.jna.ptr.LongByReference;

import capnp.schema.Schema;

public class TransactionService {
  public static final Schema.SwapTransactionReport.Reader create_swap_transaction(long bank_id, String customer_id, String notes, String submitted_by, String source, String tx_type, String pair, long delta, String fee_notes) {
    LongByReference out_len = new LongByReference();
    Pointer ptr = RustFFI.INSTANCE.create_swap_transaction(out_len, bank_id, customer_id, notes, submitted_by, source, tx_type, pair, delta, fee_notes);

    return CapnpUtil.read(ptr, out_len, message -> message.getRoot(Schema.SwapTransactionReport.factory));
  }

  public static final Schema.LiquidityTransactionReport.Reader liquidity_transacation(long bank_id, String customer_id, String notes, String submitted_by, String source, String tx_type, String pair, long x_delta, long y_delta) {
    LongByReference out_len = new LongByReference();
    Pointer ptr = RustFFI.INSTANCE.liquidity_transaction(out_len, bank_id, customer_id, notes, submitted_by, source, tx_type, pair, x_delta, y_delta);

    return CapnpUtil.read(ptr, out_len, message -> message.getRoot(Schema.LiquidityTransactionReport.factory));
  }
}
