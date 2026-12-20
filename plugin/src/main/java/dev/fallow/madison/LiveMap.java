package dev.fallow.madison;

import java.util.*;
import org.bukkit.Location;
import org.bukkit.entity.Player;
import org.bukkit.map.*;

final class LiveMap extends MapRenderer {
    static final class Session {
        int step = Atlas.FIRST_STEP;
        int lastUse = -10;
        Atlas.Place pin;
        Atlas.Frame last;
        boolean traveling;
    }

    private final Map<UUID, Session> sessions = new HashMap<>();
    private final Atlas atlas;

    LiveMap(Atlas atlas) {
        super(true);
        this.atlas = atlas;
    }

    Session session(Player p) {
        return sessions.computeIfAbsent(p.getUniqueId(), ignored -> new Session());
    }

    Session remove(Player p) {
        return sessions.remove(p.getUniqueId());
    }

    @Override
    @SuppressWarnings("deprecation") // Preserve the generator's exact Minecraft palette indices.
    public void render(MapView view, MapCanvas canvas, Player p) {
        Session s = session(p);
        Location pos = p.getLocation();
        Atlas.Frame frame = atlas.layers.get(s.step).frame(pos.getX(), pos.getZ());
        if (!frame.equals(s.last)) {
            for (int z = 0; z < 128; z++) {
                for (int x = 0; x < 128; x++) {
                    byte color = frame.pixel(x, z);
                    if (s.last == null || s.last.pixel(x, z) != color) canvas.setPixel(x, z, color);
                }
            }
            s.last = frame;
        }
        MapCursorCollection markers = new MapCursorCollection();
        if (s.pin != null) {
            Atlas.Point pin = frame.marker(s.pin.x(), s.pin.z());
            markers.addCursor(new MapCursor(pin.x(), pin.z(), (byte)0, MapCursor.Type.RED_MARKER, true));
        }
        Atlas.Point me = frame.marker(pos.getX(), pos.getZ());
        byte heading = (byte)(Math.round(pos.getYaw() / 22.5f) & 15);
        markers.addCursor(new MapCursor(me.x(), me.z(), heading, MapCursor.Type.PLAYER, true));
        canvas.setCursors(markers);
    }
}
