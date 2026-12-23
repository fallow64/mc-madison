package dev.fallow.madison;

import org.bukkit.GameMode;
import org.bukkit.entity.Player;

/** Track only permission granted by Madison during this visit. */
final class VisitorFlight {
    private boolean granted;

    void update(Player player) {
        if (player.getGameMode() != GameMode.ADVENTURE) {
            release(player);
        } else if (!player.getAllowFlight()) {
            player.setAllowFlight(true);
            granted = true;
        }
    }

    void release(Player player) {
        if (!granted) return;
        granted = false;
        var mode = player.getGameMode();
        if (mode != GameMode.CREATIVE && mode != GameMode.SPECTATOR) player.setAllowFlight(false);
    }
}
