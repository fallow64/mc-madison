package dev.fallow.madison;

import com.google.gson.Gson;
import java.io.IOException;
import java.nio.ByteBuffer;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.*;

final class Atlas {
    static final int FIRST_STEP = 4;
    static final int CITY_STEP = 32;

    static int nextStep(int step) {
        return step == CITY_STEP ? FIRST_STEP : step * 2;
    }

    record Place(String category, String name, String hint, double x, int y, double z, float yaw, float pitch) {
        static Place parse(String line) {
            String[] f = line.split("\t");
            return new Place(f[0], f[1], f[2], Integer.parseInt(f[3]) + .5, Integer.parseInt(f[4]),
                    Integer.parseInt(f[5]) + .5, Float.parseFloat(f[6]), Float.parseFloat(f[7]));
        }

        String bearing(double px, double pz) {
            int direction = (int)Math.round(Math.atan2(x - px, pz - z) * 4 / Math.PI);
            return switch (direction & 7) {
                case 0 -> "N";
                case 1 -> "NE";
                case 2 -> "E";
                case 3 -> "SE";
                case 4 -> "S";
                case 5 -> "SW";
                case 6 -> "W";
                default -> "NW";
            };
        }

        double distance(double px, double pz) {
            return Math.hypot(x - px, z - pz);
        }
    }

    record Index(int version, String[][] labels, int[][] rooms) {}
    private final Index index;
    private final ByteBuffer cells;
    final List<Place> places;
    final Map<Integer, Layer> layers = new HashMap<>();

    Atlas(Path dir) throws IOException {
        index = new Gson().fromJson(Files.readString(dir.resolve("index.json")), Index.class);
        if (index.version != 1) throw new IOException("Unsupported Madison atlas version");
        cells = ByteBuffer.wrap(read(dir, "cells.bin", 1024 * 1024 * 2));
        places = Files.readAllLines(dir.resolve("places.tsv")).stream().skip(1).map(Place::parse).toList();
        for (int step = FIRST_STEP; step <= CITY_STEP; step *= 2) {
            int side = step == 32 ? 128 : 5120 / step;
            layers.put(step, new Layer(step, side, read(dir, "atlas-" + step + ".bin", side * side),
                    step == 32 ? new byte[16384] : read(dir, "legend-" + step + ".bin", 16384)));
        }
    }

    private static byte[] read(Path dir, String name, int size) throws IOException {
        byte[] data = Files.readAllBytes(dir.resolve(name));
        if (data.length != size) throw new IOException("Invalid atlas file " + name);
        return data;
    }

    static int cell(int x, int z) {
        // Rust writes rows north to south and columns starting at the prime meridian.
        return ((z >> 2) + 512) * 1024 + ((x >> 2) & 1023);
    }

    String caption(int x, int y, int z) {
        if (x < -2048 || x >= 2048 || z < -2048 || z >= 2048) return "";
        int id = cells.getChar(cell(x, z) * 2);
        for (int[] r : index.rooms) {
            if (x >= r[0] && y >= r[1] && z >= r[2] && x <= r[3] && y <= r[4] && z <= r[5]) {
                id = r[6];
                break;
            }
        }
        String[] label = index.labels[id];
        return label[0] + (label[1].isEmpty() ? "" : " · " + label[1]);
    }

    record Layer(int step, int side, byte[] pixels, byte[] legend) {
        Frame frame(double x, double z) {
            if (step == 32) return new Frame(this, -4, 0);
            int limit = side / 2 - 64;
            return new Frame(this, Math.clamp(Math.round(x / step), -limit, limit),
                    Math.clamp(Math.round(z / step), -limit, limit));
        }
    }

    record Frame(Layer layer, int cx, int cz) {
        byte pixel(int x, int z) {
            byte ink = layer.legend[z * 128 + x];
            if (ink != 0) return ink;
            int origin = layer.side / 2 - 64;
            int offset = layer.step == 32 ? 0 : cx;
            return layer.pixels[(origin + cz + z) * layer.side + origin + offset + x];
        }

        // Map cursor coordinates are half-pixels. Preserve bearing at the edge.
        Point marker(double x, double z) {
            double dx = 2 * (x / layer.step - cx);
            double dz = 2 * (z / layer.step - cz);
            double k = Math.max(1, Math.max(Math.abs(dx), Math.abs(dz)) / 120);
            return new Point((byte)Math.round(dx / k), (byte)Math.round(dz / k));
        }
    }

    record Point(byte x, byte z) {}
}
