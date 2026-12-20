package dev.fallow.madison;

import java.nio.file.Files;
import java.nio.file.Path;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;
import static org.junit.jupiter.api.Assumptions.assumeTrue;

class AtlasTest {
    @Test void zoomCycle() {
        int step = Atlas.FIRST_STEP;
        for (int expected : new int[] {4, 8, 16, 32, 4}) {
            assertEquals(expected, step);
            step = Atlas.nextStep(step);
        }
    }

    @Test void compass() {
        var place = new Atlas.Place("", "", "", 0, 0, 0, 0, 0);
        assertEquals("N", place.bearing(0, 15));
        assertEquals("SW", place.bearing(1, -1));
        assertEquals("E", place.bearing(-3, 0));
    }

    @Test void signedGrid() {
        assertEquals(0, Atlas.cell(0, -2048));
        assertEquals(1023, Atlas.cell(-1, -2048));
        assertEquals(512, Atlas.cell(-2048, -2048));
        assertEquals(1024 * 1024 - 1, Atlas.cell(-4, 2047));
    }

    @Test void cityProjection() {
        var city = new Atlas.Layer(32, 128, new byte[16384], new byte[16384]);
        var frame = city.frame(700, 20);
        assertEquals(frame, city.frame(-1500, 20));
        assertEquals(new Atlas.Point((byte)8, (byte)0), frame.marker(0, 0));
        assertEquals(new Atlas.Point((byte)-91, (byte)19), frame.marker(-1584, 304));
        frame.pixel(0, 0);
        frame.pixel(127, 127);
    }

    @Test void continuousAcrossOriginAndPinnedBearing() {
        byte[] pixels = new byte[320 * 320];
        pixels[160 * 320 + 160] = 42;
        var layer = new Atlas.Layer(16, 320, pixels, new byte[16384]);
        assertEquals(42, layer.frame(-16, 0).pixel(65, 64));
        assertEquals(42, layer.frame(16, 0).pixel(63, 64));
        assertEquals(new Atlas.Point((byte)-120, (byte)60), layer.frame(0, 0).marker(-2000, 1000));
        layer.frame(-10000, -10000).pixel(0, 0);
        layer.frame(10000, 10000).pixel(127, 127);
    }

    @Test void exportedWorld() throws Exception {
        String dir = System.getenv("MADISON_ATLAS");
        assumeTrue(dir != null);
        Path assets = Path.of(dir);
        Path world = assets.getParent();
        assertTrue(Files.isRegularFile(world.resolve("data/madison_index/command_storage.dat")));
        for (int id : new int[] {1, 38, 91, 100, 104}) {
            assertTrue(Files.isRegularFile(world.resolve("data/minecraft/maps/" + id + ".dat")));
        }
        Path functions = world.resolve("datapacks/madison/data/madison/function");
        for (String function : new String[] {"map", "book", "nav/tick", "nav/vanilla", "nav/paper", "nav/restore"}) {
            assertTrue(Files.isRegularFile(functions.resolve(function + ".mcfunction")));
        }
        Atlas atlas = new Atlas(assets);
        assertEquals(60, atlas.places.size());
        assertTrue(atlas.caption(-650, 77, -470).startsWith("College Library"));
        for (var place : atlas.places) {
            assertFalse(atlas.caption((int)Math.floor(place.x()), place.y(), (int)Math.floor(place.z())).isBlank(), place.name());
            for (var layer : atlas.layers.values()) {
                var frame = layer.frame(place.x(), place.z());
                for (int z = 0; z < 128; z++)
                    for (int x = 0; x < 128; x++) assertNotEquals(0, frame.pixel(x, z));
            }
        }
    }
}
