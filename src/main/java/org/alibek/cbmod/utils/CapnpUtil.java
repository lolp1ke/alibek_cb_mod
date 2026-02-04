package org.alibek.cbmod.utils;

import java.io.IOException;
import java.nio.ByteBuffer;

import org.alibek.cbmod.RustFFI;
import org.capnproto.ArrayInputStream;
import org.capnproto.MessageReader;
import org.capnproto.ReaderOptions;
import org.capnproto.Serialize;
import org.jetbrains.annotations.Nullable;

import com.sun.jna.Pointer;
import com.sun.jna.ptr.LongByReference;

public final class CapnpUtil {
  @Nullable
  public static final <T> T read(@Nullable Pointer ptr, LongByReference len, RootReader<T> reader) {
    if (ptr == null || len.getValue() == 0) {
      return null;
    }
    ByteBuffer bb = ptr.getByteBuffer(0, len.getValue());

    try {
      MessageReader message = Serialize.read(new ArrayInputStream(bb), ReaderOptions.DEFAULT_READER_OPTIONS);
      return reader.read(message);
    } catch (IOException e) {
      return null;
    } finally {
      RustFFI.INSTANCE.free_buffer(ptr, len.getValue());
    }
  }

  @FunctionalInterface
  public static interface RootReader<T> {
    public T read(MessageReader message);
  }
}
