package review;

import com.google.gson.JsonArray;
import com.google.gson.JsonObject;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayDeque;
import java.util.Set;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.minecraft.client.Minecraft;
import net.minecraft.client.Screenshot;
import net.minecraft.client.gui.screens.inventory.BookViewScreen;
import net.minecraft.core.BlockPos;
import net.minecraft.core.component.DataComponents;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.item.ItemStack;
import net.minecraft.world.item.Items;
import net.minecraft.world.level.GameType;
import net.minecraft.world.level.block.ShelfBlock;
import net.minecraft.world.level.block.entity.ShelfBlockEntity;
import org.lwjgl.sdl.SDLVideo;

/** Installed only in the disposable review instance. Coordinates are eye positions. */
public final class Camera implements ClientModInitializer {
    private final ArrayDeque<String> shots = new ArrayDeque<>();
    private final boolean survey = Boolean.getBoolean("madison.survey");
    private volatile boolean busy;
    private String name;
    private int wait = 30;
    private BlockPos target;
    private String facing;
    private BookViewScreen screen;
    private int page;

    // Read the loaded block entity on the integrated server. Only a copy
    // of the middle stack crosses over to the UI thread.
    private ItemStack inspect(ServerLevel world) {
        JsonObject result = new JsonObject();
        result.addProperty("shot", name);
        result.addProperty("position", target.toShortString());
        result.addProperty("ok", false);
        try {
            result.addProperty("block", world.getBlockState(target).toString());
            var entity = world.getBlockEntity(target);
            if (!(entity instanceof ShelfBlockEntity shelf)) return ItemStack.EMPTY;
            var items = shelf.getItems();
            result.addProperty("shelf", items.toString());
            var stack = items.get(1);
            var book = stack.get(DataComponents.WRITTEN_BOOK_CONTENT);
            if (book == null) return ItemStack.EMPTY;
            result.addProperty("title", book.title().raw());
            result.addProperty("author", book.author());
            result.addProperty("resolved", book.resolved());
            JsonArray pages = new JsonArray();
            var text = book.getPages(false).stream().map(p -> p.getString()).toList();
            text.forEach(pages::add);
            result.add("pages", pages);
            result.addProperty("ok", shelf.getBlockState().getValue(ShelfBlock.FACING)
                    .getSerializedName().equals(facing) && items.get(0).getItem() == Items.BOOK
                    && stack.getItem() == Items.WRITTEN_BOOK
                    && items.get(2).getItem() == Items.WRITABLE_BOOK
                    && items.stream().allMatch(i -> i.getCount() == 1)
                    && !book.title().raw().isBlank() && book.author().equals("Madison")
                    && book.resolved() && text.size() == 2 && text.stream().noneMatch(String::isBlank));
            return stack.copy();
        } finally {
            System.out.println("BOOK_CHECK " + result);
        }
    }

    private void open(Minecraft client, ItemStack stack) {
        if (stack.isEmpty()) {
            name = null;
        } else {
            screen = new BookViewScreen(BookViewScreen.BookAccess.fromItem(stack));
            page = 0;
            client.gui.setScreen(screen);
            wait = 15;
        }
        busy = false;
    }

    public void onInitializeClient() {
        try {
            shots.addAll(Files.readAllLines(Path.of("shots.txt")));
        } catch (IOException e) {
            throw new IllegalStateException(e);
        }
        ClientTickEvents.END_CLIENT_TICK.register(this::tick);
    }

    private void tick(Minecraft client) {
        long flags = SDLVideo.SDL_GetWindowFlags(client.getWindow().handle());
        if ((flags & SDLVideo.SDL_WINDOW_HIDDEN) == 0 || (flags & SDLVideo.SDL_WINDOW_INPUT_FOCUS) != 0) {
            throw new IllegalStateException("Review window became visible or focused");
        }
        var server = client.getSingleplayerServer();
        if (busy || server == null || client.player == null || client.level == null
                || client.gui.screen() != screen) return;
        if (name != null && target == null && !client.gui.hud.isHidden()) client.gui.hud.toggle();
        if (--wait > 0) return;
        if (name != null) {
            // Give distant sections extra time to finish after large jumps.
            if (screen == null && !client.levelRenderer.hasRenderedAllSections()) {
                if (wait > -140) return;
                System.out.println("Still rendering at capture: " + name);
            }
            busy = true;
            if (target != null && screen == null) {
                server.execute(() -> {
                    var stack = inspect(server.overworld());
                    client.execute(() -> open(client, stack));
                });
                return;
            }
            String file = name + (screen != null && page == 1 ? "-page2.png" : ".png");
            Screenshot.grab(client.gameDirectory, file,
                    client.gameRenderer.mainRenderTarget(), 1, result -> client.execute(() -> {
                        System.out.println(result.getString());
                        if (screen != null && page == 0 && screen.setPage(1)) {
                            page = 1;
                            wait = 12;
                        } else {
                            if (screen != null) {
                                client.gui.setScreen(null);
                                screen = null;
                                wait = 5;
                            }
                            name = null;
                        }
                        busy = false;
                    }));
            return;
        }
        if (shots.isEmpty()) {
            client.stop();
            return;
        }
        String[] row = shots.remove().split(" ");
        if ((row.length != 7 && row.length != 11) || !row[0].matches("[a-z0-9_-]+")) {
            throw new IllegalArgumentException("Invalid camera entry");
        }
        name = row[0];
        double x = Double.parseDouble(row[1]), eye = Double.parseDouble(row[2]);
        double z = Double.parseDouble(row[3]);
        float yaw = Float.parseFloat(row[4]), pitch = Float.parseFloat(row[5]);
        int time = Integer.parseInt(row[6]);
        busy = true;
        // Book rows append the shelf block and its expected orientation.
        target = null;
        if (row.length == 11) {
            target = new BlockPos(Integer.parseInt(row[7]), Integer.parseInt(row[8]), Integer.parseInt(row[9]));
            facing = row[10];
        }
        // The survey visits nearby blocks in sequence. The check
        // above still waits for the renderer to finish rebuilding sections.
        wait = survey ? 33 : 75;
        server.execute(() -> {
            var player = server.getPlayerList().getPlayers().getFirst();
            var level = server.overworld();
            player.setGameMode(GameType.SPECTATOR);
            server.clockManager().setTotalTicks(level.dimensionType().defaultClock().orElseThrow(), time);
            server.forceGameTimeSynchronization();
            player.teleportTo(level, x, eye - 1.62, z, Set.of(), yaw, pitch, true);
            busy = false;
        });
    }
}
