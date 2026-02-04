package org.alibek.cbmod.commands.suggestions;

import java.util.Collection;
import java.util.UUID;
import java.util.concurrent.CompletableFuture;

import com.mojang.authlib.GameProfile;
import com.mojang.brigadier.context.CommandContext;
import com.mojang.brigadier.exceptions.CommandSyntaxException;
import com.mojang.brigadier.suggestion.SuggestionProvider;
import com.mojang.brigadier.suggestion.Suggestions;
import com.mojang.brigadier.suggestion.SuggestionsBuilder;

import net.minecraft.server.command.ServerCommandSource;

public class PlayerSuggestions {
  public final static PlayerSuggestions.Usernames USERNAMES = new Usernames();
  public final static PlayerSuggestions.Uuids UUIDS = new Uuids();

  private static final class Usernames
      implements SuggestionProvider<ServerCommandSource> {
    @Override
    public CompletableFuture<Suggestions> getSuggestions(CommandContext<ServerCommandSource> cx,
        SuggestionsBuilder builder) throws CommandSyntaxException {
      Collection<String> usernames = cx.getSource().getPlayerNames();
      for (String username : usernames) {
        builder.suggest(username);
      }

      return builder.buildFuture();
    }
  }
  private static final class Uuids implements SuggestionProvider<ServerCommandSource> {
    @Override
    public CompletableFuture<Suggestions> getSuggestions(CommandContext<ServerCommandSource> cx,
        SuggestionsBuilder builder) throws CommandSyntaxException {
      Collection<String> usernames = cx.getSource().getPlayerNames();
      for (String username : usernames) {
        GameProfile profile = cx.getSource().getServer().getUserCache().findByName(username).orElse(null);
        if (profile == null) {
          continue;
        }
        builder.suggest(profile.getId().toString());
      }

      return builder.buildFuture();
    }
  }
}
