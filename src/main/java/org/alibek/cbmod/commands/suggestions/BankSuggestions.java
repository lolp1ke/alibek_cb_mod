package org.alibek.cbmod.commands.suggestions;

import java.util.concurrent.CompletableFuture;

import org.alibek.cbmod.services.BankService;
import org.capnproto.StructList;

import com.mojang.brigadier.context.CommandContext;
import com.mojang.brigadier.exceptions.CommandSyntaxException;
import com.mojang.brigadier.suggestion.SuggestionProvider;
import com.mojang.brigadier.suggestion.Suggestions;
import com.mojang.brigadier.suggestion.SuggestionsBuilder;

import net.minecraft.server.command.ServerCommandSource;

import capnp.schema.Schema;

public interface BankSuggestions {
  final static BankSuggestions.Names NAMES = new Names();
  final static BankSuggestions.Ids IDS = new Ids();
  final static BankSuggestions.Owners OWNERS = new Owners();
  final static BankSuggestions.Securities SECURITIES = new Securities();

  // NOTE: these caches can be null btw
  //       rn idc so i'll deal with it when it stabs me
  public static final class CACHE {
    static StructList.Reader<Schema.Bank.Reader> BANKS = BankService.get_banks();

    public final static void update_banks() {
      BANKS = BankService.get_banks();
    }
  }

  public static final class Names implements SuggestionProvider<ServerCommandSource> {
    @Override
    public CompletableFuture<Suggestions> getSuggestions(CommandContext<ServerCommandSource> cx,
        SuggestionsBuilder builder) throws CommandSyntaxException {
      CACHE.BANKS.forEach(bank -> builder.suggest(bank.getName().toString()));
      return builder.buildFuture();
    }
  }

  public static final class Ids implements SuggestionProvider<ServerCommandSource> {
    @Override
    public CompletableFuture<Suggestions> getSuggestions(CommandContext<ServerCommandSource> cx,
        SuggestionsBuilder builder) throws CommandSyntaxException {
      CACHE.BANKS.forEach(bank -> builder.suggest((int) bank.getId()));
      return builder.buildFuture();
    }
  }

  public static final class Owners implements SuggestionProvider<ServerCommandSource> {
    @Override
    public CompletableFuture<Suggestions> getSuggestions(CommandContext<ServerCommandSource> cx,
        SuggestionsBuilder builder) throws CommandSyntaxException {
      CACHE.BANKS.forEach(bank -> builder.suggest(bank.getOwnerId().toString()));
      return builder.buildFuture();
    }
  }

  public static final class Securities implements SuggestionProvider<ServerCommandSource> {
    @Override
    public CompletableFuture<Suggestions> getSuggestions(CommandContext<ServerCommandSource> cx,
        SuggestionsBuilder builder) throws CommandSyntaxException {
      String bank_name = cx.getArgument("bank_name", String.class);
      Schema.Bank.Reader bank = BankService.get_bank_by_name(bank_name);
      if (bank == null) {
        return builder.buildFuture();
      }

      StructList.Reader<Schema.BankSecurity.Reader> securities = BankService.get_bank_securities_by_bank_id(bank.getId());
      if (securities == null) {
        return builder.buildFuture();
      }

      securities.forEach(security -> builder.suggest(security.getId().toString()));
      return builder.buildFuture();
    }
  }
}
