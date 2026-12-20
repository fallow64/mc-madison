package dev.fallow.madison;

import java.util.*;
import net.kyori.adventure.text.Component;
import org.bukkit.*;
import org.bukkit.entity.Player;
import org.bukkit.inventory.*;
import static net.kyori.adventure.text.Component.text;
import static net.kyori.adventure.text.format.NamedTextColor.*;

final class Places implements InventoryHolder {
    private final Inventory inventory;
    private final Map<Integer, Atlas.Place> stops = new HashMap<>();
    private final List<String> categories;
    private static final Material[] ICONS = { Material.BEACON, Material.BRICKS, Material.BOOK,
            Material.LEATHER_BOOTS, Material.OAK_SAPLING, Material.PAINTING, Material.CAKE,
            Material.OAK_BOAT, Material.NOTE_BLOCK, Material.EMERALD };

    Places(Atlas atlas, Player p, String category, Atlas.Place pin) {
        inventory = Bukkit.createInventory(this, 45, text(category == null ? "Madison · Nearby" : category));
        categories = atlas.places.stream().map(Atlas.Place::category).distinct().toList();
        Location here = p.getLocation();
        for (int i = 0; i < categories.size(); i++) {
            String name = categories.get(i);
            inventory.setItem(i < 5 ? 2 + i : 6 + i, item(ICONS[i % ICONS.length],
                    text(name, name.equals(category) ? GOLD : AQUA), text("Browse places", GRAY)));
        }
        List<Atlas.Place> listed = category == null
                ? atlas.places.stream().sorted(Comparator.comparingDouble(s -> s.distance(here.getX(), here.getZ()))).limit(6).toList()
                : atlas.places.stream().filter(s -> s.category().equals(category)).toList();
        for (int i = 0; i < listed.size(); i++) {
            Atlas.Place place = listed.get(i);
            int slot = (i < 3 ? 21 : 27) + i;
            stops.put(slot, place);
            inventory.setItem(slot, item(place == pin ? Material.RED_BANNER : Material.MAP,
                    text(place.name(), GOLD), text(place.hint(), WHITE),
                    text(Math.round(place.distance(here.getX(), here.getZ())) + " m away", GRAY),
                    text("Left click · Pin     Right click · Teleport", AQUA)));
        }
        inventory.setItem(36, item(Material.COMPASS, text("Nearby", AQUA)));
        if (pin != null) inventory.setItem(44, item(Material.BARRIER, text("Clear pin · " + pin.name(), RED)));
    }

    private static ItemStack item(Material type, Component name, Component... lore) {
        ItemStack stack = new ItemStack(type);
        stack.editMeta(meta -> {
            meta.itemName(name);
            meta.lore(List.of(lore));
        });
        return stack;
    }

    String category(int slot) {
        int index = slot >= 2 && slot <= 6 ? slot - 2 : slot >= 11 && slot <= 15 ? slot - 6 : -1;
        return index >= 0 && index < categories.size() ? categories.get(index) : null;
    }

    Atlas.Place stop(int slot) { return stops.get(slot); }
    @Override public Inventory getInventory() { return inventory; }
}
