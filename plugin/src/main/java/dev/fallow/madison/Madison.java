package dev.fallow.madison;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardOpenOption;
import java.time.Instant;
import java.util.List;
import org.bukkit.*;
import org.bukkit.command.*;
import org.bukkit.entity.Player;
import org.bukkit.event.*;
import org.bukkit.event.player.*;
import org.bukkit.inventory.*;
import org.bukkit.inventory.meta.MapMeta;
import org.bukkit.map.MapView;
import org.bukkit.persistence.PersistentDataType;
import org.bukkit.plugin.java.JavaPlugin;
import org.bukkit.scoreboard.Criteria;
import static net.kyori.adventure.text.Component.text;
import static net.kyori.adventure.text.format.NamedTextColor.*;

public final class Madison extends JavaPlugin implements Listener {
    private World world;
    private Atlas atlas;
    private GoSearch search;
    private TravelKit kit;
    private LiveMap renderer;
    private MapView view;
    private NamespacedKey atlasKey;

    @Override
    public void onEnable() {
        world = Bukkit.getWorlds().getFirst();
        Path dir = getServer().getLevelDirectory().resolve("madison");
        try {
            atlas = new Atlas(dir);
        } catch (IOException | RuntimeException e) {
            throw new IllegalStateException("Cannot load the Madison world assets at " + dir, e);
        }
        search = loadSearch(dir);
        kit = new TravelKit(this, atlas.places);
        var data = world.getPersistentDataContainer();
        atlasKey = new NamespacedKey(this, "atlas");
        Integer id = data.get(atlasKey, PersistentDataType.INTEGER);
        view = id == null ? null : Bukkit.getMap(id);
        if (view == null) {
            view = Bukkit.createMap(world);
            data.set(atlasKey, PersistentDataType.INTEGER, view.getId());
        }
        view.setLocked(true);
        view.setTrackingPosition(false);
        view.getRenderers().forEach(view::removeRenderer);
        renderer = new LiveMap(atlas);
        view.addRenderer(renderer);
        Bukkit.getPluginManager().registerEvents(this, this);
        Bukkit.getPluginManager().registerEvents(new DisplayShelves(world), this);
        Bukkit.getPluginManager().registerEvents(new VisitorRules(world), this);
        atlas.places.stream().filter(place -> place.name().equals("Capitol Square")).findFirst()
                .ifPresent(place -> Bukkit.getPluginManager().registerEvents(new Arrival(world, place), this));
        heartbeat();
        world.getPlayers().forEach(this::enter);
        Bukkit.getScheduler().runTaskTimer(this, () -> world.getPlayers().forEach(this::caption), 5, 5);
        Bukkit.getScheduler().runTaskTimer(this, () -> {
            heartbeat();
            for (Player p : world.getPlayers()) {
                if (!p.isDead()) equipVisitor(p);
            }
        }, 1, 10);
        getLogger().info("Loaded " + atlas.places.size() + " places on atlas #" + view.getId());
    }

    // Paper can enable plugins before the first data pack load function runs.
    // A persisted heartbeat expires after at most 30 vanilla ticks.
    private void heartbeat() {
        var board = Bukkit.getScoreboardManager().getMainScoreboard();
        var nav = board.getObjective("madison.nav");
        if (nav == null) nav = board.registerNewObjective("madison.nav", Criteria.DUMMY, text("madison.nav"));
        nav.getScore("#paper").setScore(30);
    }

    @Override
    public void onDisable() {
        if (renderer != null) {
            world.getPlayers().forEach(this::leave);
            view.removeRenderer(renderer);
        }
    }

    private boolean isAtlas(ItemStack stack) {
        return stack != null && stack.getType() == Material.FILLED_MAP
                && stack.getItemMeta() instanceof MapMeta meta && meta.hasMapView()
                && meta.getMapView() == view;
    }

    private void give(Player p) {
        boolean bedrock = renderer.session(p).guide != null;
        PlayerInventory inv = p.getInventory();
        for (int slot = 0; slot < inv.getSize(); slot++) {
            ItemStack stack = inv.getItem(slot);
            if (!isAtlas(stack)) continue;
            if (bedrock && slot != 0 && inv.getItem(0) == null) {
                inv.setItem(slot, null);
                slot = 0;
                inv.setItem(slot, stack);
            }
            if (!stack.getPersistentDataContainer().has(atlasKey)) {
                stack.editPersistentDataContainer(data -> data.set(atlasKey, PersistentDataType.BYTE, (byte)1));
                inv.setItem(slot, stack);
            }
            return;
        }
        ItemStack map = new ItemStack(Material.FILLED_MAP);
        map.editMeta(MapMeta.class, meta -> {
            meta.setMapView(view);
            meta.getPersistentDataContainer().set(atlasKey, PersistentDataType.BYTE, (byte)1);
            meta.itemName(text("Madison Atlas", GOLD));
            meta.lore(List.of(text(bedrock ? "Zoom with Madison Guide" : "Right click · Zoom", AQUA)));
        });
        if (bedrock && inv.getItem(0) == null) inv.setItem(0, map);
        else if (!bedrock && inv.getItemInOffHand().isEmpty()) inv.setItemInOffHand(map);
        else if (!inv.addItem(map).isEmpty()) p.sendMessage("Free a slot and use /atlas map.");
    }

    private void enter(Player p) {
        if (!p.isOnline() || p.getWorld() != world) return;
        // A respawn reuses this visit's setting. A new visit starts at blue hour.
        var session = renderer.session(p);
        if (Bukkit.getPluginManager().isPluginEnabled("floodgate") && BedrockGuide.supports(p)) {
            session.guide = new BedrockGuide(this, p, atlas.places);
        }
        p.setPlayerTime(session.time, false);
        if (!p.getScoreboardTags().contains("madison.paper")) {
            var nav = Bukkit.getScoreboardManager().getMainScoreboard().getObjective("madison.nav");
            if (nav != null && nav.getScore(p.getName()).isScoreSet()) {
                Bukkit.dispatchCommand(Bukkit.getConsoleSender(), "minecraft:execute as "
                        + p.getUniqueId() + " run function madison:nav/paper");
            }
            p.addScoreboardTag("madison.paper");
        }
        give(p);
        kit.giveGuide(p.getInventory(), session.guide != null);
        equipVisitor(p);
    }

    private void equipVisitor(Player p) {
        var session = renderer.session(p);
        session.flight.update(p);
        if (p.getGameMode() == GameMode.ADVENTURE) kit.refill(p.getInventory());
    }

    private void leave(Player p) {
        var session = renderer.remove(p);
        if (session != null) session.flight.release(p);
        p.resetPlayerTime();
    }

    @EventHandler public void join(PlayerJoinEvent e) {
        Player p = e.getPlayer();
        enter(p);
        if (p.getWorld() != world) return;
        if (renderer.session(p).guide != null) {
            p.sendMessage(text("Welcome to Madison! Double-tap Jump to fly or land. Hold the atlas to see your location. "
                    + "Select the compass or use /atlas to open Madison Guide.", WHITE));
            return;
        }
        p.sendMessage(text("""
                Welcome to Madison! Double-tap Jump to fly or land.

                Right-click the map to change zoom.
                Open the book to travel or change your time of day.
                Use /go <address, place or nickname> to teleport.
                Use /report <message> to flag a map issue.""", WHITE));
    }
    @EventHandler public void quit(PlayerQuitEvent e) {
        Player p = e.getPlayer();
        if (p.getWorld() == world) leave(p);
        else renderer.remove(p);
    }
    @EventHandler public void changeWorld(PlayerChangedWorldEvent e) {
        if (e.getFrom() == world) leave(e.getPlayer());
        enter(e.getPlayer());
    }
    @EventHandler public void respawn(PlayerRespawnEvent e) {
        Bukkit.getScheduler().runTask(this, () -> enter(e.getPlayer()));
    }
    private void caption(Player p) {
        var inv = p.getInventory();
        if (!isAtlas(inv.getItemInOffHand()) && !isAtlas(inv.getItemInMainHand())) return;
        p.sendActionBar(text(locationName(p), WHITE));
    }

    String locationName(Player p) {
        Location loc = p.getLocation();
        return atlas.caption(loc.getBlockX(), loc.getBlockY(), loc.getBlockZ());
    }

    private void zoom(Player p) {
        setZoom(p, Atlas.nextStep(renderer.session(p).step));
    }

    void setZoom(Player p, int step) {
        renderer.session(p).step = step;
        p.sendMap(view);
    }

    boolean active(Player p, BedrockGuide guide) {
        return p.isOnline() && !p.isDead() && p.getWorld() == world && renderer.session(p).guide == guide;
    }

    @EventHandler(ignoreCancelled = true)
    public void select(PlayerItemHeldEvent e) {
        Player p = e.getPlayer();
        if (p.getWorld() != world || !kit.isCompass(p.getInventory().getItem(e.getNewSlot()))) return;
        var guide = renderer.session(p).guide;
        int previous = e.getPreviousSlot();
        if (guide != null) Bukkit.getScheduler().runTask(this, () -> {
            if (!active(p, guide) || !kit.isCompass(p.getInventory().getItemInMainHand())) return;
            // A second tap on the selected hotbar slot sends no held-item event.
            p.getInventory().setHeldItemSlot(previous);
            use(p, true);
        });
    }

    @EventHandler public void interact(PlayerInteractEvent e) {
        Player p = e.getPlayer();
        if (p.getWorld() != world || !e.getAction().isRightClick() || e.getClickedBlock() != null) return;
        boolean compass = kit.isCompass(e.getItem()) && renderer.session(p).guide != null;
        if (!compass && !isAtlas(e.getItem())) return;
        e.setCancelled(true);
        use(p, compass);
    }

    private void use(Player p, boolean compass) {
        // A held use key repeats, and a single interaction can reach both hands.
        var s = renderer.session(p);
        int tick = p.getTicksLived();
        int last = compass ? s.lastGuide : s.lastUse;
        if (tick >= last && tick - last < 7) return;
        if (compass) {
            s.lastGuide = tick;
            s.guide.home();
        } else {
            s.lastUse = tick;
            zoom(p);
        }
    }

    void travel(Player p, Atlas.Place place) {
        var s = renderer.session(p);
        if (s.traveling) return;
        s.traveling = true;
        Location target = new Location(world, place.x(), place.y(), place.z(), place.yaw(), place.pitch());
        p.teleportAsync(target).whenComplete((ok, error) -> {
            s.traveling = false;
            if (error != null || !ok) p.sendMessage("Could not travel to " + (place.name().isBlank() ? place.hint() : place.name()));
        });
    }

    private GoSearch loadSearch(Path dir) {
        Path file = dir.resolve("search.tsv");
        List<Atlas.Place> places = List.of();
        if (Files.exists(file)) {
            try {
                places = GoData.readPlaces(file);
                getLogger().info("Loaded " + places.size() + " map entries for /go");
            } catch (IOException | RuntimeException e) {
                getLogger().warning("Cannot load " + file + ": " + e);
            }
        }
        if (places.isEmpty()) getLogger().warning("No search index. /go is limited to book destinations.");
        Path aliases = getDataFolder().toPath().resolve("nicknames.tsv");
        var lines = List.<String>of();
        try {
            if (Files.notExists(aliases)) saveResource("nicknames.tsv", false);
            lines = Files.readAllLines(aliases);
        } catch (IOException | RuntimeException e) {
            getLogger().warning("Cannot load " + aliases + ": " + e);
        }
        return new GoSearch(atlas.places, places, GoData.nicknames(lines, atlas.places, getLogger()::warning));
    }

    private void go(Player p, String[] args) {
        var session = renderer.session(p);
        if (args.length == 2 && args[0].startsWith("#")) {
            GoMenu menu = session.menu;
            if (menu == null || !menu.token().equals(args[0])) {
                p.sendMessage(text("That list expired. Search again with /go.", YELLOW));
                return;
            }
            int choice;
            try { choice = Integer.parseInt(args[1]); }
            catch (NumberFormatException e) { return; }
            if (choice > 0 && choice <= menu.places().size()) travel(p, menu.places().get(choice - 1));
            else if (choice <= 0 && choice > -menu.places().size()) p.sendMessage(menu.page(-choice));
            return;
        }
        String query = String.join(" ", args).strip();
        find(p, query);
    }

    void find(Player p, String query) {
        var session = renderer.session(p);
        if (query.isEmpty() && session.guide != null) {
            session.guide.search();
            return;
        }
        if (query.isEmpty()) {
            p.sendMessage(text("Try /go capitol, /go camp randall or /go 711 State St", YELLOW));
            return;
        }
        var result = search.find(query);
        if (session.guide != null && (result.fuzzy() || result.matches().size() != 1)) {
            session.guide.results(result, 0);
        } else if (result.matches().isEmpty()) {
            p.sendMessage(text("No Madison destination found. Try a street address or part of a name.", YELLOW));
        } else if (!result.fuzzy() && result.matches().size() == 1) {
            travel(p, result.matches().getFirst());
        } else {
            session.menu = new GoMenu(result);
            p.sendMessage(session.menu.page(0));
        }
    }

    void report(Player p, String message) {
        if (message.isBlank()) {
            p.sendMessage(text("Usage: /report <message>", YELLOW));
            return;
        }
        Location loc = p.getLocation();
        String entry = "%s %s [%s x=%d y=%d z=%d] %s%n".formatted(
                Instant.now(), p.getName(), world.getName(), loc.getBlockX(), loc.getBlockY(),
                loc.getBlockZ(), message.replaceAll("\\R", " "));
        Path file = getDataFolder().toPath().resolve("reports.txt");
        try {
            Files.createDirectories(file.getParent());
            Files.writeString(file, entry, StandardOpenOption.CREATE, StandardOpenOption.APPEND);
            p.sendMessage(text("Thanks! Your report and location were saved.", YELLOW));
        } catch (IOException e) {
            getLogger().warning("Could not append to " + file + ": " + e);
            p.sendMessage(text("Couldn't save your report. Please try again later.", YELLOW));
        }
    }

    @Override public List<String> onTabComplete(CommandSender sender, Command cmd, String label, String[] args) {
        if (cmd.getName().equals("go")) return search.complete(args);
        if (args.length != 1) return List.of();
        List<String> options = switch (cmd.getName()) {
            case "atlas" -> List.of("map", "book", "zoom");
            case "playertime" -> TimeOfDay.NAMES;
            default -> List.of();
        };
        return options.stream()
                .filter(name -> name.regionMatches(true, 0, args[0], 0, args[0].length()))
                .toList();
    }

    void setTime(Player p, int ticks) {
        renderer.session(p).time = ticks;
        p.setPlayerTime(ticks, false);
        p.sendMessage(text("Your time is now " + TimeOfDay.describe(ticks) + ".", AQUA));
    }

    @Override public boolean onCommand(CommandSender sender, Command cmd, String label, String[] args) {
        if (!(sender instanceof Player p) || p.getWorld() != world) {
            sender.sendMessage("Use this in Madison.");
            return true;
        }
        if (cmd.getName().equals("go")) {
            go(p, args);
            return true;
        }
        if (cmd.getName().equals("report")) {
            report(p, String.join(" ", args).strip());
            return true;
        }
        if (cmd.getName().equals("playertime")) {
            Integer ticks = args.length == 1 ? TimeOfDay.parse(args[0]) : null;
            if (ticks == null) return false;
            setTime(p, ticks);
            return true;
        }
        var guide = renderer.session(p).guide;
        switch (args.length == 0 ? "" : args[0]) {
            case "" -> {
                if (guide != null) guide.home();
                else kit.openBook(p);
            }
            case "map" -> give(p);
            case "book" -> kit.giveGuide(p.getInventory(), guide != null);
            case "go" -> {
                if (args.length != 2) return false;
                int id;
                try { id = Integer.parseInt(args[1]); }
                catch (NumberFormatException e) { return false; }
                if (id < 1 || id > atlas.places.size()) return false;
                travel(p, atlas.places.get(id - 1));
            }
            case "zoom" -> zoom(p);
            default -> { return false; }
        }
        return true;
    }
}
