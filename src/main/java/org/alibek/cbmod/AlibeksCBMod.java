package org.alibek.cbmod;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;

import org.alibek.cbmod.commands.Cb;
import org.alibek.cbmod.commands.Uuid;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import net.fabricmc.api.ModInitializer;
import net.fabricmc.fabric.api.command.v2.CommandRegistrationCallback;
import net.fabricmc.fabric.api.event.lifecycle.v1.ServerWorldEvents;
import net.minecraft.server.MinecraftServer;
import net.minecraft.util.WorldSavePath;
import net.minecraft.world.World;

public class AlibeksCBMod implements ModInitializer {
  public static final String MOD_ID = "alibek-cbmod";
  public static final Logger LOGGER = LoggerFactory.getLogger(MOD_ID);

  @Override
  public void onInitialize() {
    ServerWorldEvents.LOAD.register((server, world) -> {
      if (world.getRegistryKey() == World.OVERWORLD) {
        onWorldLoad(server);
      }
    });
    ServerWorldEvents.UNLOAD.register((server, world) -> {
      if (world.getRegistryKey() == World.OVERWORLD) {
        onWorldUnload(server);
      }
    });

    CommandRegistrationCallback.EVENT.register(Uuid::register);
    CommandRegistrationCallback.EVENT.register(Cb::register);
  }

  private static final void onWorldLoad(MinecraftServer server) {
    Path world_dir = server.getSavePath(WorldSavePath.ROOT);
    Path db_path = world_dir.resolve("data").resolve(MOD_ID).resolve("db.sqlite");

    try {
      Files.createDirectories(db_path.getParent());
    } catch (IOException e) {
      throw new RuntimeException("failed to create dir: ", e);
    }

    boolean is_ok = RustFFI.INSTANCE.init_db(db_path.toString());
    if (!is_ok) {
      throw new IllegalStateException("failed to init db");
    }
  }
  private static final void onWorldUnload(MinecraftServer server) {
    RustFFI.INSTANCE.shutdown_db();
  }
}
