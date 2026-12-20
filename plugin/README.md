# Madison for Paper

Use the same Minecraft Madison save in singleplayer, on vanilla servers and on Paper. The optional plugin adds a scrolling atlas, nearby places and pins. Players can use a vanilla client.

## Build and install

Use Java 25 and Paper 26.3. Build the world once using the [main README](../README.md), or use a generated save that contains the `madison/` folder. From the repository root, build the plugin with the Gradle wrapper.

```sh
(cd plugin && MADISON_ATLAS="$PWD/../Minecraft Madison/madison" ./gradlew clean build)
```

1. Stop the server and back up the current save.
2. Place the entire `Minecraft Madison` folder beside `server.properties`. Leave the bundled data pack enabled.
3. Copy `plugin/build/libs/Madison.jar` into the server's `plugins/` directory.
4. Set these properties and start Paper. Check the log for `Loaded 60 places on atlas`.

```properties
level-name=Minecraft Madison
gamemode=adventure
force-gamemode=true
difficulty=peaceful
online-mode=true
```

To switch back to the vanilla controls, stop Paper, remove the plugin JAR and restart. The data pack resumes navigation within 30 game ticks. Paper can reorganize save files on first launch, so keep the original world ZIP for singleplayer.

## Explore

Select slot 9 and right click **Madison Teleports**. Choose a category, then a destination. Hover for a preview. Use `/atlas book` to recover a missing book.

Select the empty first slot and right click air to zoom the offhand map. Sneak and right click or type `/atlas` to see the six closest places. Choose a category for more. Left click a place to pin it, or right click to teleport. A red marker shows the destination or its direction at the edge. The action bar shows straight-line distance and compass bearing. Pins and zoom reset when you leave.

Use `/atlas clear` to remove a pin, `/atlas map` to recover a missing map and `/atlas zoom` to cycle scales. Jump while falling to open the elytra, then right click with slot 2 to boost. When you run out of rockets, the plugin replenishes 32 in slot 2 within ten ticks. It leaves occupied slots and existing gear alone.

## How it works

The data pack always runs the fountains. Every ten ticks the plugin sets the `#paper` score in `madison.nav` to 30. While this score is positive the pack counts it down and skips its navigation and flight functions. When modes change, only tagged Madison maps and books are replaced.

Rust renders north-up layers at 4, 8 and 16 metres per pixel and a fixed 32-metre city view. It exports the palette bytes, legend overlays, four-metre street grid, room bounds and validated destinations alongside the save. The plugin reads these once at startup. A contextual Paper renderer shares one persistent map ID across players. It updates changed pixels when the viewport moves and uses native map cursors for heading and pins. The four framed map panels remain vanilla maps.

Run `./gradlew test` here for projection tests. Set `MADISON_ATLAS` to the absolute path of a generated world's `madison/` folder and use `./gradlew test --rerun-tasks` to also check every destination at each zoom level.
