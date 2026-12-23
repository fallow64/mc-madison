package dev.fallow.madison;

import java.util.ArrayList;
import java.util.List;
import java.util.function.Consumer;
import java.util.function.IntConsumer;
import org.bukkit.Bukkit;
import org.bukkit.entity.Player;
import org.geysermc.cumulus.form.CustomForm;
import org.geysermc.cumulus.form.Form;
import org.geysermc.cumulus.form.SimpleForm;
import org.geysermc.floodgate.api.FloodgateApi;

/** One visit. Keep all optional Floodgate types behind this class. */
final class BedrockGuide {
    private final Madison plugin;
    private final Player player;
    private final List<Atlas.Place> places;
    private int generation;

    static boolean supports(Player player) {
        return FloodgateApi.getInstance().isFloodgatePlayer(player.getUniqueId());
    }

    BedrockGuide(Madison plugin, Player player, List<Atlas.Place> places) {
        this.plugin = plugin;
        this.player = player;
        this.places = places;
    }

    // Floodgate may deliver responses off-thread or after a new form or visit.
    private void respond(int id, Runnable action) {
        if (!plugin.isEnabled()) return;
        Bukkit.getScheduler().runTask(plugin, () -> {
            if (id == generation && plugin.active(player, this)) {
                generation++;
                action.run();
            }
        });
    }

    private void send(Form form) {
        if (!FloodgateApi.getInstance().sendForm(player.getUniqueId(), form)) {
            player.sendMessage("Could not open Madison Guide. Try /atlas or /go.");
        }
    }

    static final class Menu {
        final SimpleForm.Builder form;
        final List<Runnable> actions = new ArrayList<>();

        Menu(String title, String body) {
            form = SimpleForm.builder().title(title).content(body);
        }

        void add(String label, Runnable action) {
            form.button(label);
            actions.add(action);
        }

        SimpleForm build(Consumer<Runnable> dispatch) {
            return form.validResultHandler(response -> {
                int index = response.clickedButtonId();
                if (index >= 0 && index < actions.size()) dispatch.accept(actions.get(index));
            }).build();
        }
    }

    private void show(Menu menu) {
        int id = ++generation;
        send(menu.build(action -> respond(id, action)));
    }

    private void input(String title, String prompt, String example, Consumer<String> submit) {
        int id = ++generation;
        send(CustomForm.builder().title(title).input(prompt, example).validResultHandler(response -> {
            String value = response.asInput(0).strip();
            respond(id, () -> {
                if (value.isEmpty()) home();
                else if (value.length() > 256) input(title, "Use 256 characters or fewer.", example, submit);
                else submit.accept(value);
            });
        }).build());
    }

    void home() {
        var menu = new Menu("Madison Guide", plugin.locationName(player));
        menu.add("Search destinations", this::search);
        menu.add("Explore Madison", this::categories);
        menu.add("Map zoom", this::zoom);
        menu.add("Time of day", this::time);
        menu.add("Report a map issue", () -> input("Report a map issue",
                "Your location will be included.", "What needs fixing?", value -> plugin.report(player, value)));
        show(menu);
    }

    private void categories() {
        var menu = new Menu("Explore Madison", "Choose a category.");
        places.stream().map(Atlas.Place::category).distinct().forEach(category ->
                menu.add(category, () -> {
                    var list = new Menu(category, "Choose a destination to teleport.");
                    for (var place : places) {
                        if (place.category().equals(category)) list.add(place.name(), () -> plugin.travel(player, place));
                    }
                    list.add("Back", this::categories);
                    show(list);
                }));
        menu.add("Back", this::home);
        show(menu);
    }

    void search() {
        input("Search destinations", "Address, place or nickname", "711 State St",
                query -> plugin.find(player, query));
    }

    void results(GoSearch.Result result, int start) {
        show(resultsMenu(result, start, place -> plugin.travel(player, place),
                page -> results(result, page), this::search, this::home));
    }

    static Menu resultsMenu(GoSearch.Result result, int start, Consumer<Atlas.Place> travel,
                            IntConsumer page, Runnable search, Runnable home) {
        var matches = result.matches();
        int end = Math.min(start + GoMenu.PAGE_SIZE, matches.size());
        var menu = new Menu(result.fuzzy() ? "Did you mean…" : "Search results",
                matches.isEmpty() ? "No matches. Try a street address or part of a name."
                        : "%d–%d of %d".formatted(start + 1, end, matches.size()));
        for (var place : matches.subList(start, end)) {
            menu.add(GoMenu.label(place), () -> travel.accept(place));
        }
        if (start > 0) menu.add("Previous", () -> page.accept(start - GoMenu.PAGE_SIZE));
        if (end < matches.size()) menu.add("Next", () -> page.accept(end));
        menu.add("New search", search);
        menu.add("Madison Guide", home);
        return menu;
    }

    private void zoom() {
        var menu = new Menu("Map zoom", "Select the atlas after changing scale.");
        for (int step = Atlas.FIRST_STEP; step <= Atlas.CITY_STEP; step *= 2) {
            int scale = step;
            menu.add(scale == Atlas.CITY_STEP ? "Entire city" : scale + " metres per pixel",
                    () -> plugin.setZoom(player, scale));
        }
        menu.add("Back", this::home);
        show(menu);
    }

    private void time() {
        var menu = new Menu("Time of day", "Only you see this change.");
        for (var preset : TimeOfDay.values()) {
            menu.add(preset.label + "\n" + preset.view, () -> plugin.setTime(player, preset.ticks));
        }
        menu.add("Back", this::home);
        show(menu);
    }
}
