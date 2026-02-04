package org.alibek.cbmod.commands.suggestions;

import java.util.concurrent.CompletableFuture;

import org.alibek.cbmod.services.BankService;
import org.alibek.cbmod.services.TradePairService;
import org.capnproto.StructList;

import com.mojang.brigadier.context.CommandContext;
import com.mojang.brigadier.exceptions.CommandSyntaxException;
import com.mojang.brigadier.suggestion.SuggestionProvider;
import com.mojang.brigadier.suggestion.Suggestions;
import com.mojang.brigadier.suggestion.SuggestionsBuilder;

import net.minecraft.server.command.ServerCommandSource;

import capnp.schema.Schema;

public interface TradePairSuggestions {
  final static TradePairSuggestions.Pairs PAIRS = new Pairs();

  public static final class Pairs implements SuggestionProvider<ServerCommandSource> {
    @Override
    public CompletableFuture<Suggestions> getSuggestions(CommandContext<ServerCommandSource> cx,
        SuggestionsBuilder builder) throws CommandSyntaxException {
      String bank_name = cx.getArgument("bank_name", String.class);
      Schema.Bank.Reader bank = BankService.get_bank_by_name(bank_name);
      if (bank == null) {
        return builder.buildFuture();
      }

      StructList.Reader<Schema.TradePair.Reader> trade_pairs = TradePairService.get_trade_pairs_by_bank_id(bank.getId());
      if (trade_pairs == null) {
        return builder.buildFuture();
      }

      trade_pairs.forEach(trade_pair -> builder.suggest(trade_pair.getXId() + "-" + trade_pair.getYId()));
      return builder.buildFuture();
    }
  }
}
