package dev.fallow.madison;

import org.bukkit.GameMode;
import org.bukkit.Material;
import org.bukkit.Tag;
import org.bukkit.World;
import org.bukkit.block.Shelf;
import org.bukkit.event.EventHandler;
import org.bukkit.event.Listener;
import org.bukkit.event.block.Action;
import org.bukkit.event.player.PlayerInteractEvent;
import org.bukkit.inventory.EquipmentSlot;

/** Keep the shop displays stocked and let every visitor read the same story. */
final class DisplayShelves implements Listener {
    private final World world;

    DisplayShelves(World world) {
        this.world = world;
    }

    @EventHandler(ignoreCancelled = true)
    public void onShelf(PlayerInteractEvent event) {
        var player = event.getPlayer();
        if (event.getAction() != Action.RIGHT_CLICK_BLOCK || player.getWorld() != world
                || player.getGameMode() != GameMode.ADVENTURE) return;
        var block = event.getClickedBlock();
        if (block == null || !Tag.WOODEN_SHELVES.isTagged(block.getType())) return;
        // Cancel both hands so the selected guide or map stays with the player.
        event.setCancelled(true);
        if (event.getHand() != EquipmentSlot.HAND || !(block.getState() instanceof Shelf shelf)) return;
        var story = shelf.getSnapshotInventory().getItem(1);
        if (story != null && story.getType() == Material.WRITTEN_BOOK) {
            player.openBook(story.clone());
        }
    }
}
