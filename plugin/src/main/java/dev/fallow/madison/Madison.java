package dev.fallow.madison;

import java.io.IOException;
import java.nio.file.Path;
import java.util.List;
import org.bukkit.*;
import org.bukkit.command.*;
import org.bukkit.entity.Player;
import org.bukkit.event.*;
import org.bukkit.event.inventory.*;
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
            meta.lore(List.of(text("Right click · Zoom", AQUA), text("Sneak + right click · Places", AQUA)));
        });
        if (inv.getItemInOffHand().isEmpty()) inv.setItemInOffHand(map);
        else if (!inv.addItem(map).isEmpty()) p.sendMessage("Free a slot and use /atlas map.");
    }

    private void enter(Player p) {
        if (p.getWorld() != world) return;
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
    }

    @EventHandler public void join(PlayerJoinEvent e) {
        Player p = e.getPlayer();
        enter(p);
        if (p.getWorld() == world) p.sendMessage(text("Madison · 1 + right click to zoom · 9 for teleports · 2 for fireworks", AQUA));
    }
    @EventHandler public void quit(PlayerQuitEvent e) { leave(e.getPlayer()); }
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
        if (s.pin != null) {
            long distance = Math.round(s.pin.distance(loc.getX(), loc.getZ()));
            String guidance = distance < 5 ? "Here" : distance + " m " + s.pin.bearing(loc.getX(), loc.getZ());
            line = line.append(text("  ◆ " + s.pin.name() + " · " + guidance, GOLD));
        }
        p.sendActionBar(line.append(text("  " + s.step + " m/px", AQUA)));
    }

    private void zoom(Player p) {
        var s = renderer.session(p);
        s.step = Atlas.nextStep(s.step);
        p.sendMap(view);
    }

    private void menu(Player p, String category) {
        p.openInventory(new Places(atlas, p, category, renderer.session(p).pin).getInventory());
    }

    @EventHandler public void interact(PlayerInteractEvent e) {
        Player p = e.getPlayer();
        if (p.getWorld() != world || !e.getAction().isRightClick() || !isAtlas(e.getItem())) return;
        if (e.getClickedBlock() != null && !p.isSneaking()) return;
        e.setCancelled(true);
        // A held use key repeats, and a single interaction can reach both hands.
        var s = renderer.session(p);
        int tick = p.getTicksLived();
        if (tick >= s.lastUse && tick - s.lastUse < 7) return;
        s.lastUse = tick;
        if (p.isSneaking()) menu(p, null);
        else zoom(p);
    }

    @EventHandler public void drag(InventoryDragEvent e) {
        if (e.getView().getTopInventory().getHolder() instanceof Places) e.setCancelled(true);
    }

    @EventHandler public void click(InventoryClickEvent e) {
        if (!(e.getView().getTopInventory().getHolder() instanceof Places menu)) return;
        e.setCancelled(true);
        if (!(e.getWhoClicked() instanceof Player p) || !(e.isLeftClick() || e.isRightClick())) return;
        int slot = e.getRawSlot();
        boolean teleport = e.isRightClick();
        Bukkit.getScheduler().runTask(this, () -> {
            if (!p.isOnline() || p.getWorld() != world || p.getOpenInventory().getTopInventory().getHolder() != menu) return;
            if (slot == 36 || menu.category(slot) != null) {
                menu(p, menu.category(slot));
                return;
            }
            var place = menu.stop(slot);
            if (place == null && slot != 44) return;
            p.closeInventory();
            var s = renderer.session(p);
            if (!teleport || place == null) {
                s.pin = place;
                p.sendMap(view);
                return;
            }
            travel(p, place);
        });
    }

    private void travel(Player p, Atlas.Place place) {
        var s = renderer.session(p);
        if (s.traveling) return;
        s.traveling = true;
        Location target = new Location(world, place.x(), place.y(), place.z(), place.yaw(), place.pitch());
        p.teleportAsync(target).whenComplete((ok, error) -> {
            s.traveling = false;
            if (error != null || !ok) p.sendMessage("Could not travel to " + place.name());
            else s.pin = null;
        });
    }

    @Override public boolean onCommand(CommandSender sender, Command cmd, String label, String[] args) {
        if (!(sender instanceof Player p) || p.getWorld() != world) {
            sender.sendMessage("Use this in Madison.");
            return true;
        }
        switch (args.length == 0 ? "" : args[0]) {
            case "" -> menu(p, null);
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
            case "clear" -> renderer.session(p).pin = null;
            case "zoom" -> zoom(p);
            default -> { return false; }
        }
        return true;
    }
}
