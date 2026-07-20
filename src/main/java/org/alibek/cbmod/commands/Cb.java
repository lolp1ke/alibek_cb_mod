package org.alibek.cbmod.commands;

import java.util.Optional;
import java.util.UUID;

import org.alibek.cbmod.commands.suggestions.BankSuggestions;
import org.alibek.cbmod.commands.suggestions.PlayerSuggestions;
import org.alibek.cbmod.commands.suggestions.TradePairSuggestions;
import org.alibek.cbmod.services.BankService;
import org.alibek.cbmod.services.TradePairService;
import org.alibek.cbmod.services.TransactionService;

import com.mojang.authlib.GameProfile;
import com.mojang.brigadier.CommandDispatcher;
import com.mojang.brigadier.arguments.LongArgumentType;
import com.mojang.brigadier.arguments.StringArgumentType;
import com.mojang.brigadier.context.CommandContext;
import com.mojang.brigadier.exceptions.CommandSyntaxException;

import net.minecraft.command.CommandRegistryAccess;
import net.minecraft.server.command.CommandManager;
import net.minecraft.server.command.ServerCommandSource;
import net.minecraft.server.network.ServerPlayerEntity;
import net.minecraft.text.ClickEvent;
import net.minecraft.text.HoverEvent;
import net.minecraft.text.Text;

import capnp.schema.Schema;

public final class Cb {
  private static final String CMD = "cb";

  public static final void register(
      CommandDispatcher<ServerCommandSource> dispatcher,
      CommandRegistryAccess command_registry_access,
      CommandManager.RegistrationEnvironment registration_environment) {
    dispatcher.register(
        CommandManager
            .literal(CMD)
            .then(
                CommandManager
                    .literal("bank")
                    .then(
                        CommandManager
                            .literal("create")
                            .then(
                                CommandManager
                                    .argument("bank_name", StringArgumentType.string())
                                    .executes(Cb::run_bank_create)))
                    .then(
                        CommandManager
                            .literal("get")
                            .then(
                                CommandManager
                                    .literal("id")
                                    .then(
                                        CommandManager
                                            .argument("bank_id", LongArgumentType.longArg(0))
                                            .suggests(BankSuggestions.IDS)
                                            .executes(Cb::run_bank_get_by_id)))
                            .then(
                                CommandManager
                                    .literal("name")
                                    .then(
                                        CommandManager
                                            .argument("bank_name", StringArgumentType.string())
                                            .suggests(BankSuggestions.NAMES)
                                            .executes(Cb::run_bank_get))))
                    .then(
                        CommandManager
                            .literal("security")
                            .then(
                                CommandManager
                                    .literal("create")
                                    .then(
                                        CommandManager
                                            .argument("bank_name", StringArgumentType.string())
                                            .suggests(BankSuggestions.NAMES)
                                            .then(
                                                CommandManager
                                                    .argument("security_id", StringArgumentType.string())
                                                    .executes(Cb::run_bank_security_create)))))
                    .then(
                        CommandManager
                            .literal("trade_pair")
                            .then(CommandManager
                                    .literal("create")
                                    .then(
                                        CommandManager
                                            .argument("bank_name", StringArgumentType.string())
                                            .suggests(BankSuggestions.NAMES)
                                            .then(
                                                CommandManager
                                                    .argument("x_id", StringArgumentType.string())
                                                    .suggests(BankSuggestions.SECURITIES)
                                                    .then(
                                                        CommandManager
                                                            .argument("y_id", StringArgumentType.string())
                                                            .suggests(BankSuggestions.SECURITIES)
                                                            .then(
                                                                CommandManager
                                                                    .argument("x_reserve", LongArgumentType.longArg(1))
                                                                    .then(
                                                                        CommandManager
                                                                            .argument("y_reserve", LongArgumentType.longArg(1))
                                                                            .then(
                                                                                CommandManager
                                                                                    .argument("buy_fee", LongArgumentType.longArg(0))
                                                                                    .then(
                                                                                        CommandManager
                                                                                            .argument("sell_fee", LongArgumentType.longArg(0))
                                                                                            .executes(Cb::run_bank_trade_pair_create))))))))))
                    .then(
                        CommandManager
                            .literal("authority")
                            .then(
                                CommandManager
                                    .literal("add")
                                    .then(
                                        CommandManager
                                            .argument("bank_name", StringArgumentType.string())
                                            .suggests(BankSuggestions.NAMES)
                                            .then(
                                                CommandManager
                                                    .argument("username", StringArgumentType.string())
                                                    .suggests(PlayerSuggestions.USERNAMES)
                                                    .executes(Cb::run_authority_add))))))
            .then(
                CommandManager
                    .literal("tx")
                    .then(
                        CommandManager
                            .literal("buy")
                            .then(
                                CommandManager
                                    .argument("bank_name", StringArgumentType.string())
                                    .suggests(BankSuggestions.NAMES)
                                    .then(
                                        CommandManager
                                            .argument("pair", StringArgumentType.string())
                                            .suggests(TradePairSuggestions.PAIRS)
                                            .then(
                                                CommandManager
                                                    .argument("delta", LongArgumentType.longArg(1))
                                                    .then(
                                                        CommandManager
                                                            .argument("customer_id", StringArgumentType.string())
                                                            .then(
                                                                CommandManager
                                                                    .argument("notes", StringArgumentType.string())
                                                                    .then(
                                                                        CommandManager
                                                                            .argument("fee_notes", StringArgumentType.string())
                                                                            .executes(Cb::run_tx_buy))))))))
                    .then(
                        CommandManager
                            .literal("sell")
                            .then(
                                CommandManager
                                    .argument("bank_name", StringArgumentType.string())
                                    .suggests(BankSuggestions.NAMES)
                                    .then(
                                        CommandManager
                                            .argument("pair", StringArgumentType.string())
                                            .suggests(TradePairSuggestions.PAIRS)
                                            .then(
                                                CommandManager
                                                    .argument("delta", LongArgumentType.longArg(1))
                                                    .then(
                                                        CommandManager
                                                            .argument("customer_id", StringArgumentType.string())
                                                            .then(
                                                                CommandManager
                                                                    .argument("notes", StringArgumentType.string())
                                                                    .then(
                                                                        CommandManager
                                                                            .argument("fee_notes", StringArgumentType.string())
                                                                            .executes(Cb::run_tx_sell))))))))
                    .then(
                        CommandManager
                            .literal("add")
                            .then(
                                CommandManager
                                    .argument("bank_name", StringArgumentType.string())
                                    .suggests(BankSuggestions.NAMES)
                                    .then(
                                        CommandManager
                                            .argument("pair", StringArgumentType.string())
                                            .suggests(TradePairSuggestions.PAIRS)
                                            .then(
                                                CommandManager
                                                    .argument("x_delta", LongArgumentType.longArg(1))
                                                    .then(
                                                        CommandManager
                                                            .argument("y_delta", LongArgumentType.longArg(1))
                                                            .then(
                                                                CommandManager
                                                                    .argument("customer_id", StringArgumentType.string())
                                                                    .then(
                                                                        CommandManager
                                                                            .argument("notes", StringArgumentType.string())
                                                                            .executes(Cb::run_tx_add)))))))))
            .then(
                CommandManager
                    .literal("price")
                    .then(
                        CommandManager
                            .argument("bank_name", StringArgumentType.string())
                            .suggests(BankSuggestions.NAMES)
                            .then(
                                CommandManager
                                    .argument("pair", StringArgumentType.string())
                                    .suggests(TradePairSuggestions.PAIRS)
                                    .then(
                                        CommandManager
                                            .argument("delta", LongArgumentType.longArg(1))
                                            .executes(Cb::run_price))))));
  }

  private static final int run_bank_get(CommandContext<ServerCommandSource> cx) {
    String bank_name = StringArgumentType.getString(cx, "bank_name");

    Schema.Bank.Reader bank = BankService.get_bank_by_name(bank_name);
    if (bank == null) {
      cx.getSource().sendError(Text.literal("Bank not found."));
      return -1;
    }

    // GameProfile owner = cx.getSource().getServer().getUserCache().getByUuid(UUID.fromString(bank.getOwnerId().toString())).orElse(null);
    // if (owner == null) {
    //   cx.getSource().sendError(Text.literal("Failed to retrieve server player data"));
    //   return -1;
    // }

    cx.getSource()
        .sendMessage(
            Text
                .literal("Bank name: ")
                .append(Text.literal(bank.getName().toString()).styled(style -> style.withBold(true)))
                .append(Text.literal("\nBank id: ").append(Text.literal(String.valueOf(bank.getId())).styled(style -> style.withBold(true))))
                .append(Text.literal("\nBank owner: ").append(Text.literal(bank.getOwnerId().toString()).styled(styled -> styled.withBold(true)))));

    return 1;
  }
  private static final int run_bank_get_by_id(CommandContext<ServerCommandSource> cx)
      throws CommandSyntaxException {
    long bank_id = LongArgumentType.getLong(cx, "bank_id");

    Schema.Bank.Reader bank
        = BankService.get_bank_by_id(bank_id);
    if (bank == null) {
      cx.getSource().sendError(Text.literal("Bank not found."));
      return -1;
    }

    // Optional<GameProfile> owner = cx.getSource().getServer().getUserCache().getByUuid(UUID.fromString(bank.getOwnerId().toString()));
    // String owner_id = owner.map();
    // if (owner == null) {
    //   cx.getSource().sendError(Text.literal("Failed to retrieve server player data"));
    //   return -1;
    // }

    cx.getSource()
        .sendMessage(
            Text
                .literal("Bank name: ")
                .append(Text.literal(bank.getName().toString()).styled(style -> style.withBold(true)))
                .append(Text.literal("\nBank id: ").append(Text.literal(String.valueOf(bank.getId())).styled(style -> style.withBold(true))))
                .append(Text.literal("\nBank owner: ").append(Text.literal(bank.getOwnerId().toString()).styled(styled -> styled.withBold(true)))));

    return 1;
  }
  private static final int run_bank_create(CommandContext<ServerCommandSource> cx)
      throws CommandSyntaxException {
    String bank_name = StringArgumentType.getString(cx, "bank_name");
    ServerPlayerEntity player = cx.getSource().getPlayer();
    if (player == null) {
      cx.getSource().sendError(Text.literal("Failed to retrieve server player data"));
      return -1;
    }
    String owner_id = player.getUuidAsString();
    Schema.Bank.Reader bank = BankService.create_bank(bank_name, owner_id);
    if (bank == null) {
      cx.getSource().sendError(Text.literal("Failed to create bank"));
      return -1;
    }
    cx.getSource().sendMessage(
        Text.literal("Bank `" + bank.getName().toString() + "` created"));

    BankSuggestions.CACHE.update_banks();
    return 1;
  }

  private static final int run_bank_security_create(CommandContext<ServerCommandSource> cx) throws CommandSyntaxException {
    String id = StringArgumentType.getString(cx, "security_id");
    String bank_name = StringArgumentType.getString(cx, "bank_name");
    Schema.Bank.Reader bank = BankService.get_bank_by_name(bank_name);
    if (bank == null) {
      cx.getSource().sendError(Text.literal("Bank not found."));
      return -1;
    }

    String player_id = cx.getSource().getPlayer().getUuidAsString();
    boolean is_authorized = BankService.is_authorized(bank.getId(), player_id);
    if (!is_authorized) {
      cx.getSource().sendError(Text.literal("You are not authorized to perform this action for bank `" + bank.getName() + "`."));
      return -1;
    }

    Schema.BankSecurity.Reader security
        = BankService.create_bank_security(id, bank.getId());
    if (security == null) {
      cx.getSource().sendError(Text.literal("Failed to create security."));
      return -1;
    }
    cx.getSource().sendMessage(
        Text.literal("New security created: " + security.getId().toString()));

    // securities cache update
    return 1;
  }

  private static final int run_bank_trade_pair_create(CommandContext<ServerCommandSource> cx) throws CommandSyntaxException {
    String bank_name = StringArgumentType.getString(cx, "bank_name");
    Schema.Bank.Reader bank = BankService.get_bank_by_name(bank_name);
    if (bank == null) {
      cx.getSource().sendError(Text.literal("Bank not found."));
      return -1;
    }

    String player_id = cx.getSource().getPlayer().getUuidAsString();
    boolean is_authorized = BankService.is_authorized(bank.getId(), player_id);
    if (!is_authorized) {
      cx.getSource().sendError(Text.literal("You are not authorized to perform this action for bank `" + bank.getName() + "`."));
      return -1;
    }

    String x_id = StringArgumentType.getString(cx, "x_id");
    String y_id = StringArgumentType.getString(cx, "y_id");

    long x_reserve = LongArgumentType.getLong(cx, "x_reserve");
    long y_reserve = LongArgumentType.getLong(cx, "y_reserve");

    long buy_fee = LongArgumentType.getLong(cx, "buy_fee");
    long sell_fee = LongArgumentType.getLong(cx, "sell_fee");

    Schema.TradePair.Reader trade_pair = TradePairService.create_trade_pair(bank.getId(), x_id, y_id, x_reserve, y_reserve, buy_fee, sell_fee);
    if (trade_pair == null) {
      cx.getSource().sendError(Text.literal("Failed to create trade pair."));
      return -1;
    }
    cx.getSource().sendMessage(
        Text.literal("New trade pair created.\n")
            .append(Text.literal("bank: " + bank.getName().toString() + "\n"))
            .append(Text.literal("x_id: " + x_id + "\n"))
            .append(Text.literal("y_id: " + y_id + "\n"))
            .append(Text.literal("x_reserve: " + x_reserve + "\n"))
            .append(Text.literal("y_reserve: " + y_reserve + "\n"))
            .append(Text.literal("buy_fee: " + buy_fee + "\n"))
            .append(Text.literal("sell_fee: " + sell_fee)));

    // trade pairs suggestion cache update
    return 1;
  }

  private static final int run_authority_add(CommandContext<ServerCommandSource> cx) throws CommandSyntaxException {
    String bank_name = StringArgumentType.getString(cx, "bank_name");
    Schema.Bank.Reader bank = BankService.get_bank_by_name(bank_name);
    if (bank == null) {
      cx.getSource().sendError(Text.literal("Bank not found."));
      return -1;
    }

    String player_id = cx.getSource().getPlayer().getUuidAsString();
    boolean is_authorized = BankService.is_authorized(bank.getId(), player_id);
    if (!is_authorized) {
      cx.getSource().sendError(Text.literal("You are not authorized to perform this action for bank `" + bank.getName() + "`."));
      return -1;
    }

    String username = StringArgumentType.getString(cx, "username");
    GameProfile profile = cx.getSource().getServer().getUserCache().findByName(username).orElse(null);
    if (profile == null) {
      cx.getSource().sendError(Text.literal("Failed to retrieve user profile."));
      return -1;
    }

    Schema.BankAuthority.Reader bank_authority = BankService.create_bank_authority(bank.getId(), profile.getId().toString());
    if (bank_authority == null) {
      cx.getSource().sendError(Text.literal("Failed to add authority."));
      return -1;
    }

    cx.getSource().sendMessage(
        Text.literal("User: `" + profile.getName() + "` was successfully added into authorities list of the bank: `" + bank.getName().toString() + "`."));

    return 1;
  }

  private static final int run_tx_buy(CommandContext<ServerCommandSource> cx) throws CommandSyntaxException {
    String bank_name = StringArgumentType.getString(cx, "bank_name");
    Schema.Bank.Reader bank = BankService.get_bank_by_name(bank_name);
    if (bank == null) {
      cx.getSource().sendError(Text.literal("Bank not found."));
      return -1;
    }

    String player_id = cx.getSource().getPlayer().getUuidAsString();
    boolean is_authorized = BankService.is_authorized(bank.getId(), player_id);
    if (!is_authorized) {
      cx.getSource().sendError(Text.literal("You are not authorized to perform this action for bank `" + bank.getName() + "`."));
      return -1;
    }

    String customer_id = StringArgumentType.getString(cx, "customer_id");
    String notes = StringArgumentType.getString(cx, "notes");

    String pair = StringArgumentType.getString(cx, "pair");
    long delta = LongArgumentType.getLong(cx, "delta");

    String fee_notes = StringArgumentType.getString(cx, "fee_notes");

    ServerPlayerEntity player = cx.getSource().getPlayer();
    if (player == null) {
      cx.getSource().sendError(Text.literal("Failed to retrieve server player data"));
      return -1;
    }

    Schema.SwapTransactionReport.Reader swap_report = TransactionService.create_swap_transaction(bank.getId(), customer_id, notes, player.getUuidAsString(), "command", "buy", pair, delta, fee_notes);
    if (swap_report == null) {
      cx.getSource().sendError(Text.literal("Failed to execute transaction."));
      return -1;
    }

    Schema.SwapTransaction.Reader swap_transaction = swap_report.getSwap();
    Schema.AuditTransaction.Reader x_audit = swap_report.getAuditX();
    Schema.AuditTransaction.Reader y_audit = swap_report.getAuditY();
    Schema.Fee.Reader fee = swap_report.getFee();
    Schema.Transaction.Reader transaction = swap_report.getTransaction();

    cx.getSource().sendMessage(
        Text.literal("Swap transaction created.\n")
            .append(Text.literal("Bank: " + bank.getName().toString() + "\n"))
            .append(Text.literal("Trade pair: " + pair + "\n"))
            .append(Text.literal("X audit:\n")
                    .append(Text.literal("- Delta: " + swap_transaction.getXDelta() + "\n"))
                    .append(Text.literal("- Before: " + x_audit.getReserveBefore() + "\n"))
                    .append(Text.literal("- After: " + x_audit.getReserveAfter() + "\n")))
            .append(Text.literal("Y audit:\n")
                    .append(Text.literal("- Delta: " + swap_transaction.getYDelta() + "\n"))
                    .append(Text.literal("- Before: " + y_audit.getReserveBefore() + "\n"))
                    .append(Text.literal("- After: " + y_audit.getReserveAfter() + "\n")))
            .append(Text.literal("fee amount: " + fee.getFeeAmount() + "\n"))
            .append(Text.literal("Tx hash: ")
                    .append(Text.literal(transaction.getTxHash().toString())
                            .styled(style -> style.withHoverEvent(new HoverEvent.ShowText(Text.literal("Click to Copy"))))
                            .styled(style -> style.withClickEvent(new ClickEvent.CopyToClipboard(transaction.getTxHash().toString()))))));
    return 1;
  }

  private static final int run_tx_sell(CommandContext<ServerCommandSource> cx) throws CommandSyntaxException {
    String bank_name = StringArgumentType.getString(cx, "bank_name");
    Schema.Bank.Reader bank = BankService.get_bank_by_name(bank_name);
    if (bank == null) {
      cx.getSource().sendError(Text.literal("Bank not found."));
      return -1;
    }

    String player_id = cx.getSource().getPlayer().getUuidAsString();
    boolean is_authorized = BankService.is_authorized(bank.getId(), player_id);
    if (!is_authorized) {
      cx.getSource().sendError(Text.literal("You are not authorized to perform this action for bank `" + bank.getName() + "`."));
      return -1;
    }

    String customer_id = StringArgumentType.getString(cx, "customer_id");
    String notes = StringArgumentType.getString(cx, "notes");

    String pair = StringArgumentType.getString(cx, "pair");
    long delta = LongArgumentType.getLong(cx, "delta");

    String fee_notes = StringArgumentType.getString(cx, "fee_notes");

    ServerPlayerEntity player = cx.getSource().getPlayer();
    if (player == null) {
      cx.getSource().sendError(Text.literal("Failed to retrieve server player data"));
      return -1;
    }

    Schema.SwapTransactionReport.Reader swap_report = TransactionService.create_swap_transaction(bank.getId(), customer_id, notes, player.getUuidAsString(), "command", "sell", pair, delta, fee_notes);
    if (swap_report == null) {
      cx.getSource().sendError(Text.literal("Failed to execute transaction."));
      return -1;
    }

    Schema.SwapTransaction.Reader swap_transaction = swap_report.getSwap();
    Schema.AuditTransaction.Reader audit_x = swap_report.getAuditX();
    Schema.AuditTransaction.Reader audit_y = swap_report.getAuditY();
    Schema.Fee.Reader fee = swap_report.getFee();
    Schema.Transaction.Reader transaction = swap_report.getTransaction();

    cx.getSource().sendMessage(
        Text.literal("Swap transaction created.\n")
            .append(Text.literal("Bank: " + bank.getName().toString() + "\n"))
            .append(Text.literal("Trade pair: " + pair + "\n"))
            .append(Text.literal("X audit:\n")
                    .append(Text.literal("- Delta: " + swap_transaction.getXDelta() + "\n"))
                    .append(Text.literal("- Before: " + audit_x.getReserveBefore() + "\n"))
                    .append(Text.literal("- After: " + audit_x.getReserveAfter() + "\n")))
            .append(Text.literal("Y audit:\n")
                    .append(Text.literal("- Delta: " + swap_transaction.getYDelta() + "\n"))
                    .append(Text.literal("- Before: " + audit_y.getReserveBefore() + "\n"))
                    .append(Text.literal("- After: " + audit_y.getReserveAfter() + "\n")))
            .append(Text.literal("fee amount: " + fee.getFeeAmount() + "\n"))
            .append(Text.literal("Notes: " + transaction.getNotes()) + "\n")
            .append(Text.literal("Tx hash: " + transaction.getTxHash().toString()))

    );
    return 1;
  }
  private static final int run_tx_add(CommandContext<ServerCommandSource> cx) throws CommandSyntaxException {
    String bank_name = StringArgumentType.getString(cx, "bank_name");
    Schema.Bank.Reader bank = BankService.get_bank_by_name(bank_name);
    if (bank == null) {
      cx.getSource().sendError(Text.literal("Bank not found."));
      return -1;
    }

    String player_id = cx.getSource().getPlayer().getUuidAsString();
    boolean is_authorized = BankService.is_authorized(bank.getId(), player_id);
    if (!is_authorized) {
      cx.getSource().sendError(Text.literal("You are not authorized to perform this action for bank `" + bank.getName() + "`."));
      return -1;
    }

    String customer_id = StringArgumentType.getString(cx, "customer_id");
    String notes = StringArgumentType.getString(cx, "notes");

    String pair = StringArgumentType.getString(cx, "pair");
    long x_delta = LongArgumentType.getLong(cx, "x_delta");
    long y_delta = LongArgumentType.getLong(cx, "y_delta");

    ServerPlayerEntity player = cx.getSource().getPlayer();
    if (player == null) {
      cx.getSource().sendError(Text.literal("Failed to retrieve server player data"));
      return -1;
    }

    Schema.LiquidityTransactionReport.Reader liquidity_transacation = TransactionService.liquidity_transacation(bank.getId(), customer_id, notes, player.getUuidAsString(), "command", "add", pair, x_delta, y_delta);
    if (liquidity_transacation == null) {
      cx.getSource().sendError(Text.literal("Failed to execute transaction."));
      return -1;
    }

    Schema.Transaction.Reader transaction = liquidity_transacation.getTransaction();
    Schema.AuditTransaction.Reader audit_x = liquidity_transacation.getAuditX();
    Schema.AuditTransaction.Reader audit_y = liquidity_transacation.getAuditY();

    cx.getSource().sendMessage(
        Text.literal("Liquidity transaction created.\n")
            .append(Text.literal("Bank: " + bank.getName().toString() + "\n"))
            .append(Text.literal("Trade pair: " + pair + "\n"))
            .append(Text.literal("X audit:\n")
                    .append(Text.literal("- Delta: " + x_delta + "\n"))
                    .append(Text.literal("- Before: " + audit_x.getReserveBefore() + "\n"))
                    .append(Text.literal("- After: " + audit_x.getReserveAfter() + "\n")))
            .append(Text.literal("Y audit:\n")
                    .append(Text.literal("- Delta: " + y_delta + "\n"))
                    .append(Text.literal("- Before: " + audit_y.getReserveBefore() + "\n"))
                    .append(Text.literal("- After: " + audit_y.getReserveAfter() + "\n")))
            .append(Text.literal("Notes: " + transaction.getNotes() + "\n"))
            .append(Text.literal("Tx hash: " + transaction.getTxHash().toString()))

    );

    return 1;
  }

  private static final int run_price(CommandContext<ServerCommandSource> cx) throws CommandSyntaxException {
    String bank_name = StringArgumentType.getString(cx, "bank_name");
    Schema.Bank.Reader bank = BankService.get_bank_by_name(bank_name);
    if (bank == null) {
      cx.getSource().sendError(Text.literal("Bank not found."));
      return -1;
    }

    String pair = StringArgumentType.getString(cx, "pair");
    Long delta = LongArgumentType.getLong(cx, "delta");

    Schema.PriceCheckReport.Reader price_report = TradePairService.price_check(bank.getId(), pair, delta);
    if (price_report == null) {
      cx.getSource().sendError(Text.literal("Failed to compose price report."));
      return -1;
    }

    Schema.TradePair.Reader trade_pair = price_report.getTradePair();

    cx.getSource().sendMessage(
        Text.literal("Price to buy/sell " + pair + "\n")
            .append(Text.literal("Bank: " + bank.getName().toString() + "\n"))
            .append(Text.literal("BUY:\n")
                    .append(Text.literal("- Price: " + price_report.getBuyPrice() + "\n"))
                    .append(Text.literal("- Fee: " + price_report.getBuyFee() + "\n")))
            .append(Text.literal("SELL:\n")
                    .append(Text.literal("- Price: " + price_report.getSellPrice() + "\n"))
                    .append(Text.literal("- Fee: " + price_report.getSellFee() + "\n")))
            .append(Text.literal("Trade pair:\n")
                    .append(Text.literal("- X:\n")
                            .append(Text.literal("-- ID: " + trade_pair.getXId() + "\n"))
                            .append(Text.literal("-- Reserve: " + trade_pair.getXReserve() + "\n")))
                    .append(Text.literal("- Y:\n")
                            .append(Text.literal("-- ID: " + trade_pair.getYId() + "\n"))
                            .append(Text.literal("-- Reserve: " + trade_pair.getYReserve() + "\n")))
                    .append(Text.literal("- Fee rates:\n")
                            .append(Text.literal("-- Buy: " + trade_pair.getBuyFee() + "‰"
                                                 + "\n"))
                            .append(Text.literal("-- Sell: " + trade_pair.getSellFee() + "‰"
                                                 + "\n"))))

    );

    return 1;
  }
}
