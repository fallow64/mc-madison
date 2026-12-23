package dev.fallow.madison;

import io.papermc.paper.event.player.AsyncPlayerSpawnLocationEvent;
import org.bukkit.Location;
import org.bukkit.World;
import org.bukkit.event.EventHandler;
import org.bukkit.event.Listener;
import org.bukkit.event.player.PlayerRespawnEvent;

/** Use the generator's checked landing if Paper resolves spawn under the city. */
record Arrival(World world, Atlas.Place capitol) implements Listener {
    Location landing() {
        return new Location(world, capitol.x(), capitol.y(), capitol.z(), capitol.yaw(), capitol.pitch());
    }

    boolean belowCity(Location location) {
        return location.getWorld() == world && location.getY() < 0;
    }

    @EventHandler public void login(AsyncPlayerSpawnLocationEvent event) {
        if (belowCity(event.getSpawnLocation())) event.setSpawnLocation(landing());
    }

    @EventHandler public void respawn(PlayerRespawnEvent event) {
        if (belowCity(event.getRespawnLocation())) event.setRespawnLocation(landing());
    }
}
