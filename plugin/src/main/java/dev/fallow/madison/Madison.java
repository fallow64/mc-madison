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
        heartbeat();
        world.getPlayers().forEach(this::enter);
        Bukkit.getScheduler().runTaskTimer(this, () -> world.getPlayers().forEach(this::caption), 5, 5);
        Bukkit.getScheduler().runTaskTimer(this, () -> {
            heartbeat();
            for (Player p : world.getPlayers()) {
                if (p.getGameMode() == GameMode.ADVENTURE && !p.isDead()) kit.refill(p.getInventory());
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
        PlayerInventory inv = p.getInventory();
        for (int slot = 0; slot < inv.getSize(); slot++) {
            ItemStack stack = inv.getItem(slot);
            if (!isAtlas(stack)) continue;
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
            meta.lore(List.of(text("Right click · Zoom", AQUA)));
        });
        if (inv.getItemInOffHand().isEmpty()) inv.setItemInOffHand(map);
        else if (!inv.addItem(map).isEmpty()) p.sendMessage("Free a slot and use /atlas map.");
    }

    private void enter(Player p) {
        if (!p.isOnline() || p.getWorld() != world) return;
        // A respawn reuses this visit's setting. A new visit starts at blue hour.
        p.setPlayerTime(renderer.session(p).time, false);
        if (!p.getScoreboardTags().contains("madison.paper")) {
            var nav = Bukkit.getScoreboardManager().getMainScoreboard().getObjective("madison.nav");
            if (nav != null && nav.getScore(p.getName()).isScoreSet()) {
                Bukkit.dispatchCommand(Bukkit.getConsoleSender(), "minecraft:execute as @a[name="
                        + p.getName() + "] run function madison:nav/paper");
            }
            p.addScoreboardTag("madison.paper");
        }
        give(p);
        kit.giveBook(p.getInventory());
        if (p.getGameMode() == GameMode.ADVENTURE) kit.refill(p.getInventory());
    }

    private void leave(Player p) {
        renderer.remove(p);
        p.resetPlayerTime();
    }

    @EventHandler public void join(PlayerJoinEvent e) {
        Player p = e.getPlayer();
        enter(p);
        if (p.getWorld() == world) p.sendMessage(text("""
                Welcome to Madison!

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
        Location loc = p.getLocation();
        var s = renderer.session(p);
        String name = atlas.caption(loc.getBlockX(), loc.getBlockY(), loc.getBlockZ());
        var line = text(name, WHITE);
        p.sendActionBar(line.append(text("  " + s.step + " m/px", AQUA)));
    }

    private void zoom(Player p) {
        var s = renderer.session(p);
        s.step = Atlas.nextStep(s.step);
        p.sendMap(view);
    }

    @EventHandler public void interact(PlayerInteractEvent e) {
        Player p = e.getPlayer();
        if (p.getWorld() != world || !e.getAction().isRightClick() || !isAtlas(e.getItem())) return;
        if (e.getClickedBlock() != null) return;
        e.setCancelled(true);
        // A held use key repeats, and a single interaction can reach both hands.
        var s = renderer.session(p);
        int tick = p.getTicksLived();
        if (tick >= s.lastUse && tick - s.lastUse < 7) return;
        s.lastUse = tick;
        zoom(p);
    }

    private void travel(Player p, Atlas.Place place) {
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
        if (query.isEmpty()) {
            p.sendMessage(text("Try /go capitol, /go camp randall or /go 711 State St", YELLOW));
            return;
        }
        var result = search.find(query);
        if (result.matches().isEmpty()) {
            p.sendMessage(text("No Madison destination found. Try a street address or part of a name.", YELLOW));
        } else if (!result.fuzzy() && result.matches().size() == 1) {
            travel(p, result.matches().getFirst());
        } else {
            session.menu = new GoMenu(result);
            p.sendMessage(session.menu.page(0));
        }
    }

    private void report(Player p, String message) {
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
            renderer.session(p).time = ticks;
            p.setPlayerTime(ticks, false);
            p.sendMessage(text("Your time is now " + TimeOfDay.describe(ticks) + ".", AQUA));
            return true;
        }
        switch (args.length == 0 ? "" : args[0]) {
            case "" -> kit.openBook(p);
            case "map" -> give(p);
            case "book" -> kit.giveBook(p.getInventory());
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
