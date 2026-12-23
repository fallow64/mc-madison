package dev.fallow.madison;

import java.util.List;
import java.util.Map;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class GoSearchTest {
    private static Atlas.Place place(String name, String hint, int x) {
        return new Atlas.Place("Test", name, hint, x, 70, 10, 0, 0);
    }

    private final Atlas.Place capitol = place("Capitol Square", "View of the dome", 1);
    private final Atlas.Place west = place("Léo’s Café", "711 West Main Street", 2);
    private final Atlas.Place east = place("Léo’s Café", "711 East Main Street", 3);
    private final Atlas.Place house = place("", "123 State Avenue", 4);
    private final GoSearch search = new GoSearch(List.of(capitol),
            List.of(west, east, house, place("Capitol Square", "1 Main Street", 5)),
            Map.of("capitol", "Capitol Square", "dome", "Capitol Square", "invalid", "Missing"));

    @Test void prefersCuratedViewsAndResolvesNicknames() {
        for (String q : List.of("CAPITOL", "Capitol Sq.", "dome", "capit")) {
            assertEquals(new GoSearch.Result(List.of(capitol), false), search.find(q));
        }
        assertTrue(search.find("invalid").matches().isEmpty());
        assertTrue(search.find("view of the dome").matches().isEmpty());
        assertEquals(5, search.find("1 Main St").matches().getFirst().x());
    }

    @Test void keepsDistinctBranchesAndAcceptsPartialWords() {
        for (String q : List.of("Leos Cafe", "Léo's   Café", "caf", "leo")) {
            assertEquals(List.of(west, east), search.find(q).matches());
        }
    }

    @Test void matchesHouseNumbersAndAbbreviationsWithoutGuessingWrongAddresses() {
        assertEquals(List.of(west), search.find("711 W. Main St.").matches());
        assertEquals(List.of(east), search.find("711 e mai").matches());
        assertEquals(List.of(house), search.find("123 State Ave").matches());
        assertEquals(List.of(house), search.find("123").matches());
        for (String q : List.of("", "  ... ", "712 East Main St", "123 State St", "711 n main", "12", "71")) {
            assertTrue(search.find(q).matches().isEmpty(), q);
        }
    }

    @Test void sharedAddressesHaveOneArrivalAndEachBusinessCanStillBeFound() {
        var books = place("Bookshop", "711 W. Main St.", 2);
        var duplicate = place("Leo's Cafe", "711 W Main St", 2);
        var shared = new GoSearch(List.of(), List.of(west, books, duplicate, east), Map.of());
        assertEquals(List.of(west), shared.find("711 West Main Street").matches());
        assertEquals(List.of(west), shared.find("711 west ma").matches());
        assertEquals(List.of(books), shared.find("bookshop").matches());
        assertEquals(List.of(west, east), shared.find("leo's cafe").matches());
    }

    @Test void suggestsSingleEditCorrections() {
        for (String q : List.of("captiol", "captol", "capitoll", "capitol squarx")) {
            assertEquals(new GoSearch.Result(List.of(capitol), true), search.find(q), q);
        }
        assertTrue(search.find("zzzzzz").matches().isEmpty());
    }

    @Test void completesOnlyTheRemainingWords() {
        assertEquals(List.of("Main Street"), search.complete(new String[]{"711", "w", "ma"}));
        assertEquals(List.of("West Main Street", "East Main Street"), search.complete(new String[]{"711", ""}));
        assertEquals(List.of("Léo’s Café"), search.complete(new String[]{"leo"}));
        assertEquals(List.of("dome"), search.complete(new String[]{"do"}));
    }
}
