package review;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayDeque;
import java.util.Locale;
import java.util.Set;
import java.util.concurrent.atomic.AtomicInteger;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.minecraft.client.Minecraft;
import net.minecraft.client.Screenshot;
import net.minecraft.world.level.GameType;
import org.lwjgl.sdl.SDLVideo;

/** A spectator at the midpoint loads the scene while the lens follows the move. */
public final class MoveCamera implements ClientModInitializer {
    public record Pose(double x, double y, double z, float yaw, float pitch) {
        static Pose parse(String[] row, int i) {
            return new Pose(Double.parseDouble(row[i]), Double.parseDouble(row[i + 1]),
                Double.parseDouble(row[i + 2]), Float.parseFloat(row[i + 3]), Float.parseFloat(row[i + 4]));
        }
        Pose mix(Pose end, double t) {
            return new Pose(x + (end.x - x) * t, y + (end.y - y) * t, z + (end.z - z) * t,
                (float) (yaw + Math.IEEEremainder(end.yaw - yaw, 360) * t),
                (float) (pitch + (end.pitch - pitch) * t));
        }
    }

    private static MoveCamera instance;
    private final ArrayDeque<String> shots = new ArrayDeque<>();
    private final AtomicInteger pending = new AtomicInteger();
    private Pose start, end;
    private Pose[] path;
    private String name;
    private int wait = 30, frames, index;
    private volatile boolean teleporting;
    private boolean ready, aligned;

    public void onInitializeClient() {
        try {
            shots.addAll(Files.readAllLines(Path.of("shots.txt")));
        } catch (IOException e) {
            throw new IllegalStateException(e);
        }
        instance = this;
        ClientTickEvents.END_CLIENT_TICK.register(this::tick);
    }

    private static void check(Minecraft client) {
        long flags = SDLVideo.SDL_GetWindowFlags(client.getWindow().handle());
        if ((flags & SDLVideo.SDL_WINDOW_HIDDEN) == 0 || (flags & SDLVideo.SDL_WINDOW_INPUT_FOCUS) != 0
                || (flags & SDLVideo.SDL_WINDOW_NOT_FOCUSABLE) == 0) {
            throw new IllegalStateException("Review window became visible or focusable");
        }
    }

    private static Pose[] readPath(String name, int frames) {
        var file = Path.of(name + ".poses");
        if (Files.notExists(file)) return null;
        try {
            var lines = Files.readAllLines(file);
            if (lines.size() != frames) throw new IllegalStateException("Wrong pose count in " + file);
            return lines.stream().map(line -> Pose.parse(line.split(" "), 0)).toArray(Pose[]::new);
        } catch (IOException e) {
            throw new IllegalStateException(e);
        }
    }

    public static Pose pose() {
        var c = instance;
        if (c == null || c.name == null || c.teleporting) return null;
        c.aligned = true;
        if (c.path != null) return c.path[Math.min(c.index, c.frames - 1)];
        return c.start.mix(c.end, Math.min(1.0, c.index / (c.frames - 1.0)));
    }

    // Advance only after submitting this pose for readback. While PNG writers
    // catch up, keep rendering the same pose instead of dropping frames.
    public static void rendered() {
        var c = instance;
        if (c == null || !c.aligned) return;
        c.aligned = false;
        var client = Minecraft.getInstance();
        check(client);
        if (!c.ready || c.index >= c.frames || c.pending.get() >= 8 ||
                client.gui.screen() != null || !client.gui.hud.isHidden()) return;
        var target = client.gameRenderer.mainRenderTarget();
        if (c.index == 0) System.out.println("FILM " + c.name + " " + target.width + "x" + target.height);
        String file = String.format(Locale.ROOT, "%s-%04d.png", c.name, c.index++);
        c.pending.incrementAndGet();
        Screenshot.grab(client.gameDirectory, file, target, 1, result -> {
            System.out.println(result.getString());
            c.pending.decrementAndGet();
        });
    }

    private void tick(Minecraft client) {
        check(client);
        var server = client.getSingleplayerServer();
        if (teleporting || server == null || client.player == null || client.level == null
                || client.gui.screen() != null) return;
        if (name != null && !client.gui.hud.isHidden()) client.gui.hud.toggle();
        if (ready) {
            if (index < frames || pending.get() > 0) return;
            System.out.println("FINISHED " + name);
            ready = false;
            name = null;
        }
        if (--wait > 0) return;
        if (name != null) {
            if (!client.levelRenderer.hasRenderedAllSections()) {
                if (wait > -140) return;
                System.out.println("Still rendering at capture: " + name);
            }
            ready = true;
            return;
        }
        if (shots.isEmpty()) {
            client.stop();
            return;
        }
        String[] row = shots.remove().split(" ");
        name = row[0];
        frames = Integer.parseInt(row[1]);
        int time = Integer.parseInt(row[2]);
        start = Pose.parse(row, 3);
        end = Pose.parse(row, 8);
        path = readPath(name, frames);
        Pose middle = path == null ? start.mix(end, .5) : path[frames / 2];
        index = 0;
        wait = 75;
        teleporting = true;
        server.execute(() -> {
            var player = server.getPlayerList().getPlayers().getFirst();
            var level = server.overworld();
            player.setGameMode(GameType.SPECTATOR);
            server.clockManager().setTotalTicks(level.dimensionType().defaultClock().orElseThrow(), time);
            server.forceGameTimeSynchronization();
            player.teleportTo(level, middle.x, middle.y - 1.62, middle.z, Set.of(),
                    middle.yaw, middle.pitch, true);
            teleporting = false;
        });
    }
}
