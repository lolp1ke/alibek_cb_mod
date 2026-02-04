package org.alibek.cbmod.services;

import org.alibek.cbmod.RustFFI;
import org.alibek.cbmod.utils.CapnpUtil;
import org.capnproto.StructList;
import org.jetbrains.annotations.Nullable;

import com.sun.jna.Pointer;
import com.sun.jna.ptr.LongByReference;

import capnp.schema.Schema;

public final class TradePairService {
  @Nullable
  public static final Schema.TradePair.Reader create_trade_pair(long bank_id, String x_id, String y_id, long x_reserve, long y_reserve, long buy_fee, long sell_fee) {
    LongByReference out_len = new LongByReference();
    Pointer ptr = RustFFI.INSTANCE.create_trade_pair(out_len, bank_id, x_id, y_id, x_reserve, y_reserve, buy_fee, sell_fee);

    return CapnpUtil.read(ptr, out_len, message -> message.getRoot(Schema.TradePair.factory));
  }

  @Nullable
  public static final StructList.Reader<Schema.TradePair.Reader> get_trade_pairs() {
    LongByReference out_len = new LongByReference();
    Pointer ptr = RustFFI.INSTANCE.get_trade_pairs(out_len);

    return CapnpUtil.read(ptr, out_len, message -> message.getRoot(Schema.TradePair.listFactory));
  }

  @Nullable
  public static final StructList.Reader<Schema.TradePair.Reader> get_trade_pairs_by_bank_id(long bank_id) {
    LongByReference out_len = new LongByReference();
    Pointer ptr = RustFFI.INSTANCE.get_trade_pairs_by_bank_id(out_len, bank_id);

    return CapnpUtil.read(ptr, out_len, message -> message.getRoot(Schema.TradePair.listFactory));
  }

  @Nullable
  public static final Schema.PriceCheckReport.Reader price_check(long bank_id, String pair, long delta) {
    LongByReference out_len = new LongByReference();
    Pointer ptr = RustFFI.INSTANCE.price_check(out_len, bank_id, pair, delta);

    return CapnpUtil.read(ptr, out_len, message -> message.getRoot(Schema.PriceCheckReport.factory));
  }
}
