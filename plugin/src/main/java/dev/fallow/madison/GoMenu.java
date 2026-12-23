package dev.fallow.madison;

import java.util.List;
import java.util.UUID;
import net.kyori.adventure.text.Component;
import static net.kyori.adventure.text.Component.text;
import static net.kyori.adventure.text.event.ClickEvent.runCommand;
import static net.kyori.adventure.text.format.NamedTextColor.*;

record GoMenu(String token, List<Atlas.Place> places, boolean fuzzy) {
    static final int PAGE_SIZE = 6;

    GoMenu(GoSearch.Result result) {
        // Old chat links must never select an entry from a later search.
        this("#" + UUID.randomUUID(), result.matches(), result.fuzzy());
    }

    // Positive choices are one-based destinations. Zero and negative choices
    // reopen the list at the corresponding zero-based offset.
    private Component link(String label, int index) {
        return text(label, AQUA).clickEvent(runCommand("/go " + token + " " + index));
    }

    private static String coords(Atlas.Place place) {
        return "X %d  Z %d".formatted((int)Math.floor(place.x()), (int)Math.floor(place.z()));
    }

    static String label(Atlas.Place place) {
        String label = place.name();
        if (place.category().isEmpty() && !place.hint().isEmpty()) {
            label = label.isEmpty() ? place.hint() : label + " · " + place.hint();
        }
        if (place.category().isEmpty() && place.hint().isEmpty()) label += " · " + coords(place);
        return label;
    }

    Component page(int start) {
        int end = Math.min(start + PAGE_SIZE, places.size());
        var message = Component.text().append(text(fuzzy ? "Did you mean…" : "Click a destination", YELLOW));
        for (int i = start; i < end; i++) {
            var place = places.get(i);
            message.append(link("\n› " + label(place), i + 1).hoverEvent(text("Teleport · " + coords(place))));
        }
        if (places.size() > PAGE_SIZE) {
            message.append(text("\n"));
            if (start > 0) message.append(link("‹ Back  ", -(start - PAGE_SIZE)));
            message.append(text("%d–%d of %d".formatted(start + 1, end, places.size()), GRAY));
            if (end < places.size()) message.append(link("  Next ›", -end));
        }
        return message.build();
    }
}
