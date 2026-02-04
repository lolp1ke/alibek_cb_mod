package org.alibek.cbmod;

import java.nio.file.Path;

import com.sun.jna.Library;
import com.sun.jna.Native;
import com.sun.jna.Pointer;
import com.sun.jna.ptr.LongByReference;

public interface RustFFI extends Library {
  public static final RustFFI INSTANCE = load_lib();

  void connect_sqlite();
  void start_webserver();

  // Utils
  void free_buffer(Pointer ptr, long len);
  // END

  // Bank
  Pointer create_bank(LongByReference out_len, String bank_name, String owner_id);
  Pointer create_bank_authority(LongByReference out_len, long bank_id, String user_id);
  boolean is_authorized(long bank_id, String user_id);

  Pointer get_banks(LongByReference out_len);
  Pointer get_bank_by_id(LongByReference out_len, long id);
  Pointer get_bank_by_name(LongByReference out_len, String bank_name);

  Pointer create_bank_security(LongByReference out_len, String id, long bank_id);
  Pointer get_bank_securities(LongByReference out_len);
  Pointer get_bank_securities_by_bank_id(LongByReference out_len, long bank_id);

  Pointer create_trade_pair(LongByReference out_len, long bank_id, String x_id, String y_id, long x_reserve, long y_reserve, long buy_fee, long sell_fee);
  Pointer get_trade_pairs(LongByReference out_len);
  Pointer get_trade_pairs_by_bank_id(LongByReference out_len, long bank_id);
  Pointer price_check(LongByReference out_len, long bank_id, String pair, long delta);

  Pointer create_swap_transaction(LongByReference out_len, long bank_id, String customer_id, String notes, String submitted_by, String source, String tx_type, String pair, long delta, String fee_notes);
  Pointer liquidity_transaction(LongByReference out_len, long bank_id, String customer_id, String notes, String submitted_by, String source, String tx_type, String pair, long x_delta, long y_delta);
  // END

  private static RustFFI
  load_lib() {
    try {
      String lib_name = "alibek_cb_rs";
      String os = System.getProperty("os.name").toLowerCase();
      String lib_file;

      if (os.contains("mac")) {
        lib_file = "lib" + lib_name + ".dylib";
      } else if (os.contains("win")) {
        lib_file = lib_name + ".dll";
      } else {
        lib_file = "lib" + lib_name + ".so";
      }

      String project_dir = System.getProperty("project.dir");
      Path native_path = Path.of(project_dir, "build", "natives", lib_file);

      System.out.println("Loading Rust library from: " + native_path);
      return (RustFFI) Native.load(native_path.toAbsolutePath().toString(), RustFFI.class);
    } catch (Throwable e) {
      throw new RuntimeException("Failed to load Rust library", e);
    }
  }
}
