package dev.fallow.madison;

import java.util.ArrayList;
import java.util.List;
import net.kyori.adventure.text.Component;
import net.kyori.adventure.text.format.TextColor;
import org.bukkit.Material;
import org.bukkit.NamespacedKey;
import org.bukkit.entity.Player;
import org.bukkit.inventory.ItemStack;
import org.bukkit.inventory.PlayerInventory;
import org.bukkit.inventory.meta.BookMeta;
import org.bukkit.inventory.meta.FireworkMeta;
import org.bukkit.persistence.PersistentDataType;

import static net.kyori.adventure.text.Component.text;
import static net.kyori.adventure.text.event.ClickEvent.*;
import static net.kyori.adventure.text.format.NamedTextColor.*;
import static net.kyori.adventure.text.format.TextDecoration.BOLD;

final class TravelKit {
    private final NamespacedKey bookKey;
    private final ItemStack book;
    private final ItemStack compass = new ItemStack(Material.COMPASS);
    private final ItemStack wings = new ItemStack(Material.ELYTRA);
    private final ItemStack rockets = new ItemStack(Material.FIREWORK_ROCKET, 64);

    TravelKit(Madison plugin, List<Atlas.Place> places) {
        bookKey = new NamespacedKey(plugin, "teleports");
        book = new ItemStack(Material.WRITTEN_BOOK);
        book.editMeta(BookMeta.class, meta -> {
            meta.title(text("Madison Teleports"));
            meta.author(text("Madison"));
            meta.itemName(text("Madison Teleports", AQUA));
            meta.lore(List.of(text("Right click · Teleport to " + places.size() + " places", YELLOW)));
            meta.getPersistentDataContainer().set(bookKey, PersistentDataType.BYTE, (byte)1);
            meta.pages(pages(places));
        });
        compass.editMeta(meta -> {
            meta.itemName(text("Madison Guide", AQUA));
            meta.lore(List.of(text("Select to explore Madison", YELLOW)));
            meta.getPersistentDataContainer().set(bookKey, PersistentDataType.BYTE, (byte)1);
        });
        wings.editMeta(meta -> meta.setUnbreakable(true));
        rockets.editMeta(FireworkMeta.class, meta -> meta.setPower(1));
    }

    // Match the signed vanilla book, including page order and hover descriptions.
    static List<Component> pages(List<Atlas.Place> places) {
        var ink = TextColor.color(0x143B4C);
        var teal = TextColor.color(0x00675F);
        var red = TextColor.color(0x932F20);
        var contents = Component.text().append(text("Madison Teleports\n", ink, BOLD))
                .append(text("CONTENTS\n\n", red));
        List<Component> pages = new ArrayList<>();
        for (int start = 0; start < places.size(); start += 6) {
            String category = places.get(start).category();
            int number = pages.size() + 1;
            if (number > 1) contents.append(Component.newline());
            contents.append(text("%02d  %s".formatted(number, category), teal).clickEvent(changePage(number + 1)));
            var page = Component.text().append(text(category, ink, BOLD));
            for (int i = start; i < Math.min(start + 6, places.size()); i++) {
                var place = places.get(i);
                page.append(text("\n\n> " + place.name(), teal)
                        .clickEvent(runCommand("/atlas go " + (i + 1)))
                        .hoverEvent(text("Teleport to " + place.name() + "\n", AQUA).append(text(place.hint(), WHITE))));
            }
            pages.add(page.append(text("\n< Contents", red).clickEvent(changePage(1))).build());
        }
        contents.append(text("\n> Time of day", teal).clickEvent(changePage(pages.size() + 2)));
        var page = Component.text().append(text("Time of day\n", ink, BOLD))
                .append(text("Only you see\nthis change.\n", red));
        for (var preset : TimeOfDay.values()) {
            page.append(text("\n> " + preset.label + "\n", teal)
                    .clickEvent(runCommand("/playertime " + preset.ticks))
                    .hoverEvent(text("Try " + preset.view, AQUA)));
        }
        pages.add(page.append(text("\n< Contents", teal).clickEvent(changePage(1))).build());
        pages.addFirst(contents.build());
        return pages;
    }

    void openBook(Player p) {
        p.openBook(book);
    }

    boolean isCompass(ItemStack stack) {
        return stack != null && stack.getType() == Material.COMPASS && stack.getPersistentDataContainer().has(bookKey);
    }

    void giveGuide(PlayerInventory inv, boolean bedrock) {
        ItemStack guide = bedrock ? compass : book;
        boolean found = false;
        ItemStack[] contents = inv.getContents();
        for (int slot = 0; slot < contents.length; slot++) {
            ItemStack stack = contents[slot];
            if (isCompass(stack) || (stack != null && stack.getType() == Material.WRITTEN_BOOK
                    && stack.getPersistentDataContainer().has(bookKey))) {
                found = true;
                if (!stack.isSimilar(guide)) inv.setItem(slot, guide.clone());
            }
        }
        if (found) return;
        if (empty(inv.getItem(8))) inv.setItem(8, guide.clone());
        else if (!inv.addItem(guide.clone()).isEmpty()) inv.getHolder().sendMessage("Free a slot and use /atlas book.");
    }

    private static boolean empty(ItemStack stack) {
        return stack == null || stack.isEmpty();
    }

    void refill(PlayerInventory inv) {
        if (empty(inv.getChestplate()) && !inv.contains(Material.ELYTRA)
                && inv.getItemInOffHand().getType() != Material.ELYTRA) {
            inv.setChestplate(wings.clone());
        }
        refillRockets(inv);
    }

    // Top up below 32. Other kinds of rocket count toward the total but are never overwritten.
    private void refillRockets(PlayerInventory inv) {
        int count = 0;
        for (ItemStack stack : inv.getContents()) {
            if (stack != null && stack.getType() == Material.FIREWORK_ROCKET) count += stack.getAmount();
        }
        if (count >= 32) return;
        ItemStack[] contents = inv.getContents();
        for (int slot = 0; slot < contents.length; slot++) {
            if (contents[slot] != null && contents[slot].isSimilar(rockets)) {
                inv.setItem(slot, rockets.clone());
                return;
            }
        }
        if (empty(inv.getItem(1))) inv.setItem(1, rockets.clone());
    }
}
