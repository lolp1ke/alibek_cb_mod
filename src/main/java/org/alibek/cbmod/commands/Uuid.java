package org.alibek.cbmod.commands;

import java.util.Collection;
import java.util.UUID;
import java.util.concurrent.CompletableFuture;

import com.mojang.authlib.GameProfile;
import com.mojang.brigadier.CommandDispatcher;
import com.mojang.brigadier.arguments.StringArgumentType;
import com.mojang.brigadier.context.CommandContext;
import com.mojang.brigadier.exceptions.CommandSyntaxException;
import com.mojang.brigadier.suggestion.SuggestionProvider;
import com.mojang.brigadier.suggestion.Suggestions;
import com.mojang.brigadier.suggestion.SuggestionsBuilder;

import net.minecraft.command.CommandRegistryAccess;
import net.minecraft.server.command.CommandManager;
import net.minecraft.server.command.ServerCommandSource;
import net.minecraft.server.network.ServerPlayerEntity;
import net.minecraft.text.ClickEvent;
import net.minecraft.text.HoverEvent;
import net.minecraft.text.Text;

public class Uuid {
  public static void register(CommandDispatcher<ServerCommandSource> dispatcher,
      CommandRegistryAccess command_registry_access,
      CommandManager.RegistrationEnvironment registration_environment) {
    dispatcher.register(CommandManager.literal("uuid").executes(Uuid::run_self).then(CommandManager.argument("player_username", StringArgumentType.word()).suggests(new UuidSuggestionProvider()).executes(Uuid::run_username)));
  }

  private static int run_self(CommandContext<ServerCommandSource> cx)
      throws CommandSyntaxException {
    ServerPlayerEntity player = cx.getSource().getPlayer();
    return run(cx, player.getUuid());
  }

  private static int run_username(CommandContext<ServerCommandSource> cx)
      throws CommandSyntaxException {
    String username = StringArgumentType.getString(cx, "player_username");
    GameProfile profile = cx.getSource().getServer().getUserCache().findByName(username).orElse(null);

    if (profile == null) {
      cx.getSource().sendMessage(Text.literal("Player has never joined the server before."));
      return 0;
    }

    return run(cx, profile.getId());
  }

  private static int run(CommandContext<ServerCommandSource> cx, UUID uuid)
      throws CommandSyntaxException {
    String uuid_str = uuid.toString();
    cx.getSource()
        .sendMessage(Text.literal(uuid_str)
                .styled(style -> style.withClickEvent(new ClickEvent.CopyToClipboard(uuid_str)).withHoverEvent(new HoverEvent.ShowText(Text.literal("Click to Copy")))));
    return 1;
  }

  private static final class UuidSuggestionProvider
      implements SuggestionProvider<ServerCommandSource> {
    @Override
    public CompletableFuture<Suggestions> getSuggestions(CommandContext<ServerCommandSource> cx,
        SuggestionsBuilder builder) throws CommandSyntaxException {
      Collection<String> player_usernames = cx.getSource().getPlayerNames();
      for (String player_username : player_usernames) {
        builder.suggest(player_username);
      }

      return builder.buildFuture();
    }
  }
}
