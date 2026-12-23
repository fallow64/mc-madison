package dev.fallow.madison;

import java.util.Arrays;
import java.util.List;
import java.util.Locale;

enum TimeOfDay {
    AFTERNOON("Afternoon", 8600, "Bascom Hill"),
    SUNSET("Sunset", 12000, "Union Terrace"),
    BLUE_HOUR("Blue hour", 12900, "State Street"),
    MIDNIGHT("Midnight", 18000, "Capitol Square");

    static final List<String> NAMES = Arrays.stream(values())
            .map(time -> time.name().toLowerCase(Locale.ROOT)).toList();
    final String label;
    final int ticks;
    final String view;

    TimeOfDay(String label, int ticks, String view) {
        this.label = label;
        this.ticks = ticks;
        this.view = view;
    }

    static Integer parse(String value) {
        for (var preset : values()) {
            if (preset.name().equalsIgnoreCase(value)) return preset.ticks;
        }
        if (!value.matches("[0-9]{1,5}")) return null;
        int ticks = Integer.parseInt(value);
        return ticks < 24000 ? ticks : null;
    }

    static String describe(int ticks) {
        for (var preset : values()) {
            if (preset.ticks == ticks) return preset.label.toLowerCase(Locale.ROOT);
        }
        return ticks + (ticks == 1 ? " tick" : " ticks");
    }
}
