package dev.fallow.madison;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.*;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import static net.kyori.adventure.text.event.ClickEvent.runCommand;
import static org.junit.jupiter.api.Assertions.*;
import static org.junit.jupiter.api.Assumptions.assumeTrue;

class GoDataTest {
    @Test void readsBlockCentersAndPreservesMissingFields(@TempDir Path dir) throws IOException {
        var file = dir.resolve("search.tsv");
        String header = "name\taddress\tx\ty\tz\tyaw\tpitch\n";
        Files.writeString(file, header + "\t1 Park St\t-9\t64\t5\t90\t0\nPark\t\t1\t62\t-4\t0\t0\n");
        var places = GoData.readPlaces(file);
        assertEquals(new Atlas.Place("", "", "1 Park St", -8.5, 64, 5.5, 90, 0), places.getFirst());
        assertEquals("", places.getLast().hint());
        Files.writeString(file, header + "Park\t\t5000\t62\t-4\t0\t0\n");
        assertThrows(IOException.class, () -> GoData.readPlaces(file));
    }

    @Test void paginatesClickableDestinations() {
        var place = new Atlas.Place("", "", "711 State Street", 0, 64, 0, 0, 0);
        var menu = new GoMenu(new GoSearch.Result(Collections.nCopies(7, place), false));
        var first = menu.page(0).children();
        assertEquals(runCommand("/go " + menu.token() + " 1"), first.get(1).clickEvent());
        assertEquals(runCommand("/go " + menu.token() + " -6"), first.getLast().clickEvent());
        assertEquals(runCommand("/go " + menu.token() + " 7"), menu.page(6).children().get(1).clickEvent());
    }

    @Test void exportedSearch() throws IOException {
        String dir = System.getenv("MADISON_ATLAS");
        assumeTrue(dir != null);
        var atlas = new Atlas(Path.of(dir));
        var aliases = GoData.nicknames(Files.readAllLines(Path.of("src/main/resources/nicknames.tsv")),
                atlas.places, message -> fail(message));
        var file = Path.of(dir, "search.tsv");
        var places = Files.exists(file) ? GoData.readPlaces(file) : List.<Atlas.Place>of();
        var search = new GoSearch(atlas.places, places, aliases);
        assertEquals("Union Terrace", search.find("terrace").matches().getFirst().name());
        assertTrue(search.find("captiol").fuzzy());
        if (!Files.exists(file)) return;
        var address = search.find("711 State St").matches();
        assertEquals(1, address.size());
        assertEquals("711 State Street", address.getFirst().hint());
        var books = search.find("University Books").matches().getFirst();
        for (String query : List.of("711 State St", "MOKA", "University Book Store", "Eat the Best Pizza")) {
            var result = search.find(query);
            assertFalse(result.fuzzy(), query);
            assertEquals(1, result.matches().size(), query);
            assertEquals(landing(books), landing(result.matches().getFirst()), query);
        }
        assertTrue(search.find("Starbucks").matches().size() > 1);
        var arrivals = new HashMap<String, List<Number>>();
        for (var place : places) {
            if (place.hint().isEmpty()) continue;
            var first = arrivals.computeIfAbsent(place.hint(), k -> landing(place));
            assertEquals(first, landing(place), place.hint());
        }
    }

    private static List<Number> landing(Atlas.Place place) {
        return List.of(place.x(), place.y(), place.z(), place.yaw(), place.pitch());
    }
}
