package dev.fallow.madison;

import java.lang.reflect.Proxy;
import org.bukkit.GameMode;
import org.bukkit.entity.Player;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class VisitorFlightTest {
    private GameMode mode = GameMode.ADVENTURE;
    private boolean allowed;
    private final VisitorFlight flight = new VisitorFlight();
    private final Player player = (Player) Proxy.newProxyInstance(Player.class.getClassLoader(),
            new Class<?>[]{Player.class}, (proxy, method, args) -> switch (method.getName()) {
                case "getGameMode" -> mode;
                case "getAllowFlight" -> allowed;
                case "setAllowFlight" -> { allowed = (boolean) args[0]; yield null; }
                default -> throw new AssertionError(method);
            });

    @Test void grantAdventureFlightAndRestoreAfterRespawn() {
        assertFalse(allowed);
        flight.update(player);
        assertTrue(allowed);
        allowed = false;
        flight.update(player);
        assertTrue(allowed);
        flight.release(player);
        assertFalse(allowed);
        mode = GameMode.SURVIVAL;
        flight.update(player);
        assertFalse(allowed);
    }

    @Test void leaveOtherFlightGrantsAlone() {
        allowed = true;
        flight.update(player);
        flight.release(player);
        assertTrue(allowed);
        allowed = false;
        flight.update(player);
        mode = GameMode.CREATIVE;
        flight.update(player);
        assertTrue(allowed);
    }
}
