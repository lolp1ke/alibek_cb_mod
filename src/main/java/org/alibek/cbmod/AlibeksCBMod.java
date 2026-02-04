package org.alibek.cbmod;

import org.alibek.cbmod.commands.Cb;
import org.alibek.cbmod.commands.Uuid;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

import net.fabricmc.api.ModInitializer;
import net.fabricmc.fabric.api.command.v2.CommandRegistrationCallback;

public class AlibeksCBMod implements ModInitializer {
  public static final String MOD_ID = "alibek-cbmod";
  public static final Logger LOGGER = LoggerFactory.getLogger(MOD_ID);

  @Override
  public void onInitialize() {
    RustFFI.INSTANCE.connect_sqlite();
    // RustFFI.INSTANCE.start_webserver();

    CommandRegistrationCallback.EVENT.register(Uuid::register);
    CommandRegistrationCallback.EVENT.register(Cb::register);
  }
}
