package org.alibek.cbmod.services;

import org.alibek.cbmod.AlibeksCBMod;
import org.alibek.cbmod.RustFFI;
import org.alibek.cbmod.utils.CapnpUtil;
import org.capnproto.StructList;
import org.jetbrains.annotations.Nullable;

import com.sun.jna.Pointer;
import com.sun.jna.ptr.LongByReference;

import capnp.schema.Schema;

public final class BankService {
  @Nullable
  public static final Schema.Bank.Reader create_bank(String bank_name, String owner_id) {
    LongByReference out_len = new LongByReference();
    Pointer ptr = RustFFI.INSTANCE.create_bank(out_len, bank_name, owner_id);

    return CapnpUtil.read(ptr, out_len, message -> message.getRoot(Schema.Bank.factory));
  }

  @Nullable
  public static final Schema.BankAuthority.Reader create_bank_authority(long bank_id, String user_id) {
    LongByReference out_len = new LongByReference();
    Pointer ptr = RustFFI.INSTANCE.create_bank_authority(out_len, bank_id, user_id);

    return CapnpUtil.read(ptr, out_len, message -> message.getRoot(Schema.BankAuthority.factory));
  }
  @Nullable
  public static final boolean is_authorized(long bank_id, String user_id) {
    return RustFFI.INSTANCE.is_authorized(bank_id, user_id);
  }

  @Nullable
  public static final StructList.Reader<Schema.Bank.Reader> get_banks() {
    LongByReference out_len = new LongByReference();
    Pointer ptr = RustFFI.INSTANCE.get_banks(out_len);

    return CapnpUtil.read(ptr, out_len, message -> message.getRoot(Schema.Bank.listFactory));
  }

  @Nullable
  public static final Schema.Bank.Reader get_bank_by_name(String bank_name) {
    LongByReference out_len = new LongByReference();
    Pointer ptr = RustFFI.INSTANCE.get_bank_by_name(out_len, bank_name);

    return CapnpUtil.read(ptr, out_len, message -> message.getRoot(Schema.Bank.factory));
  }
  @Nullable
  public static final Schema.Bank.Reader get_bank_by_id(long id) {
    LongByReference out_len = new LongByReference();
    Pointer ptr = RustFFI.INSTANCE.get_bank_by_id(out_len, id);

    try {
      return CapnpUtil.read(ptr, out_len, message -> message.getRoot(Schema.Bank.factory));
    } catch (Exception err) {
      AlibeksCBMod.LOGGER.error(err.toString());
      return null;
    }
  }

  @Nullable
  public static final Schema.BankSecurity.Reader create_bank_security(String id, long bank_id) {
    LongByReference out_len = new LongByReference();
    Pointer ptr = RustFFI.INSTANCE.create_bank_security(out_len, id, bank_id);

    return CapnpUtil.read(ptr, out_len, message -> message.getRoot(Schema.BankSecurity.factory));
  }
  @Nullable
  public static final StructList.Reader<Schema.BankSecurity.Reader> get_bank_securities_by_bank_id(long bank_id) {
    LongByReference out_len = new LongByReference();
    Pointer ptr = RustFFI.INSTANCE.get_bank_securities_by_bank_id(out_len, bank_id);

    return CapnpUtil.read(ptr, out_len, message -> message.getRoot(Schema.BankSecurity.listFactory));
  }
}
