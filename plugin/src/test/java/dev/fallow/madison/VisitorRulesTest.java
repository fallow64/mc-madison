package dev.fallow.madison;

import com.destroystokyo.paper.event.player.PlayerLaunchProjectileEvent;
import java.lang.reflect.Proxy;
import org.bukkit.GameMode;
import org.bukkit.Location;
import org.bukkit.World;
import org.bukkit.entity.*;
import org.bukkit.event.entity.EntityShootBowEvent;
import org.bukkit.event.player.PlayerDropItemEvent;
import org.bukkit.inventory.EquipmentSlot;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class VisitorRulesTest {
    private static <T> T stub(Class<T> type, Object world, GameMode mode) {
        return type.cast(Proxy.newProxyInstance(type.getClassLoader(), new Class<?>[]{type},
                (proxy, method, args) -> switch (method.getName()) {
                    case "getWorld" -> world;
                    case "getGameMode" -> mode;
                    default -> throw new AssertionError(method);
                }));
    }

    @Test void onlyRecoverVoidSpawnsInMadison() {
        var world = stub(World.class, null, null);
        var arrival = new Arrival(world, new Atlas.Place("Landmarks", "Capitol Square", "",
                689.5, 79, -273.5, -41, -16));
        assertTrue(arrival.belowCity(new Location(world, 689.5, -63, -273.5)));
        assertFalse(arrival.belowCity(new Location(world, -351.5, 64, -255.5)));
        assertFalse(arrival.belowCity(new Location(stub(World.class, null, null), 0, -63, 0)));
        assertEquals(79, arrival.landing().getY());
        assertEquals(-41, arrival.landing().getYaw());
    }

    @Test void onlyAdventureVisitorsAreRestricted() {
        var world = stub(World.class, null, null);
        var rules = new VisitorRules(world);
        var rocket = stub(Firework.class, world, null);
        var arrow = stub(Arrow.class, world, null);
        for (var location : new World[]{world, stub(World.class, null, null)}) {
            for (var mode : GameMode.values()) {
                var player = stub(Player.class, location, mode);
                boolean restricted = location == world && mode == GameMode.ADVENTURE;
                var drop = new PlayerDropItemEvent(player, stub(Item.class, location, null));
                rules.drop(drop);
                assertEquals(restricted, drop.isCancelled());
                for (var projectile : new Projectile[]{rocket, arrow}) {
                    var launch = new PlayerLaunchProjectileEvent(player, null, projectile);
                    rules.launch(launch);
                    var shot = new EntityShootBowEvent(player, null, null, projectile, EquipmentSlot.HAND, 1, true);
                    rules.shoot(shot);
                    assertEquals(restricted && projectile == rocket, launch.isCancelled());
                    assertEquals(restricted && projectile == rocket, shot.isCancelled());
                }
            }
        }
    }
}
