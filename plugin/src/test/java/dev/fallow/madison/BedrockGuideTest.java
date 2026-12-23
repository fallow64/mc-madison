package dev.fallow.madison;

import java.util.List;
import java.util.stream.IntStream;
import org.geysermc.cumulus.form.SimpleForm;
import org.geysermc.cumulus.form.impl.FormDefinitions;
import org.junit.jupiter.api.Test;
import static org.junit.jupiter.api.Assertions.*;

class BedrockGuideTest {
    private final List<Atlas.Place> places = IntStream.rangeClosed(1, 7)
            .mapToObj(i -> new Atlas.Place("", "", i + " State Street", i, 80, 0, 0, 0)).toList();
    private String action;

    private SimpleForm page(List<Atlas.Place> matches, int start, boolean fuzzy) {
        return BedrockGuide.resultsMenu(new GoSearch.Result(matches, fuzzy), start,
                place -> action = place.hint(), offset -> action = "page " + offset,
                () -> action = "search", () -> action = "home").build(Runnable::run);
    }

    private void choose(SimpleForm form, int index, String label, String expected) throws Exception {
        assertEquals(label, form.buttons().get(index).text());
        action = null;
        FormDefinitions.instance().definitionFor(form).handleFormResponse(form, Integer.toString(index));
        assertEquals(expected, action);
    }

    @Test void pagingKeepsTheRightDestination() throws Exception {
        choose(page(places, 0, false), 6, "Next", "page 6");
        choose(page(places, 6, false), 0, "7 State Street", "7 State Street");
        choose(page(places, 6, false), 1, "Previous", "page 0");
    }

    @Test void retryAndSuggestions() throws Exception {
        choose(page(List.of(), 0, false), 0, "New search", "search");
        choose(page(List.of(), 0, false), 1, "Madison Guide", "home");
        var suggestion = page(places.subList(0, 1), 0, true);
        assertEquals("Did you mean…", suggestion.title());
        choose(suggestion, 0, "1 State Street", "1 State Street");
    }
}
