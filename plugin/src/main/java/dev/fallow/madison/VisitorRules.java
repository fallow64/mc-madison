package dev.fallow.madison;

import com.destroystokyo.paper.event.player.PlayerLaunchProjectileEvent;
import org.bukkit.GameMode;
import org.bukkit.World;
import org.bukkit.entity.Firework;
import org.bukkit.entity.Player;
import org.bukkit.event.EventHandler;
import org.bukkit.event.Listener;
import org.bukkit.event.entity.EntityShootBowEvent;
import org.bukkit.event.player.PlayerDropItemEvent;

final class VisitorRules implements Listener {
    private final World world;

    VisitorRules(World world) {
        this.world = world;
    }

    private boolean visitor(Player player) {
        return player.getWorld() == world && player.getGameMode() == GameMode.ADVENTURE;
    }

    @EventHandler(ignoreCancelled = true)
    public void drop(PlayerDropItemEvent event) {
        if (visitor(event.getPlayer())) event.setCancelled(true);
    }

    // Paper sends flight boosts through PlayerElytraBoostEvent instead.
    @EventHandler(ignoreCancelled = true)
    public void launch(PlayerLaunchProjectileEvent event) {
        if (event.getProjectile() instanceof Firework && visitor(event.getPlayer())) {
            event.setCancelled(true);
        }
    }

    @EventHandler(ignoreCancelled = true)
    public void shoot(EntityShootBowEvent event) {
        if (event.getProjectile() instanceof Firework && event.getEntity() instanceof Player player
                && visitor(player)) event.setCancelled(true);
    }
}
