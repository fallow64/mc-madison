package dev.fallow.madison;

import java.util.Collections;
import java.util.List;
import java.util.Objects;
import net.kyori.adventure.text.Component;
import org.junit.jupiter.api.Test;
import static net.kyori.adventure.text.event.ClickEvent.*;
import static org.junit.jupiter.api.Assertions.*;

class TimeOfDayTest {
    @Test void visitorsStartAtBlueHourAndHaveIndependentTimes() {
        var first = new LiveMap.Session();
        assertEquals(12900, first.time);
        first.time = TimeOfDay.parse("sunset");
        assertEquals(12000, first.time);
        assertEquals(12900, new LiveMap.Session().time);
    }

    @Test void acceptsPresetsAndTicksWithinOneDay() {
        assertEquals(List.of("afternoon", "sunset", "blue_hour", "midnight"), TimeOfDay.NAMES);
        assertEquals(List.of(8600, 12000, 12900, 18000),
                TimeOfDay.NAMES.stream().map(TimeOfDay::parse).toList());
        assertEquals(12900, TimeOfDay.parse("Blue_Hour"));
        assertEquals("blue hour", TimeOfDay.describe(12900));
        assertEquals("6000 ticks", TimeOfDay.describe(6000));
        assertEquals(0, TimeOfDay.parse("0"));
        assertEquals(23999, TimeOfDay.parse("23999"));
        for (String invalid : List.of("", "-1", "24000", "999999999999999", "12.5", "night", "@a")) {
            assertNull(TimeOfDay.parse(invalid), invalid);
        }
    }

    @Test void everyoneGetsTheSamePersonalTimeLinks() {
        var stop = new Atlas.Place("Places", "Example", "Visit", 0, 64, 0, 0, 0);
        var pages = TravelKit.pages(Collections.nCopies(60, stop));
        assertEquals(12, pages.size());
        assertEquals(changePage(12), pages.getFirst().children().getLast().clickEvent());
        assertEquals(List.of(runCommand("/playertime 8600"), runCommand("/playertime 12000"),
                        runCommand("/playertime 12900"), runCommand("/playertime 18000"), changePage(1)),
                pages.getLast().children().stream().map(Component::clickEvent).filter(Objects::nonNull).toList());
    }
}
