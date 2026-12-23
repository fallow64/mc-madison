# Madison for Paper

Use the same Minecraft Madison save in singleplayer, on vanilla servers and on Paper. The optional plugin adds a scrolling atlas. Players can use a vanilla client.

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

To switch back to the vanilla controls, stop Paper, remove the plugin JAR and restart. The data pack resumes navigation within 30 game ticks. Paper can reorganize save files on first launch, so keep a copy of the original world for singleplayer.

## Explore

Select slot 9 and right click **Madison Teleports**. Choose a category, then a destination. Hover for a preview. Type `/atlas` to open the same book without holding it, or `/atlas book` to recover a missing copy.

Each visit starts at blue hour. Use the **Time of day** page in Madison Teleports or type `/playertime sunset`. The command accepts `afternoon`, `sunset`, `blue_hour`, `midnight` or a tick from 0 through 23999. Everyone can use it. It changes only your view and lasts through respawns until you leave Madison.

In Adventure mode, right-click a Little Free Library shelf to read the story. The book stays on the shelf for the next visitor. Shop displays stay stocked, even if you click with your guide in hand.

Select the empty first slot and right click air to zoom the offhand map. The action bar shows the name of where you are. Zoom resets when you leave.

Use `/atlas map` to recover a missing map and `/atlas zoom` to cycle scales. Jump while falling to open the elytra, then right click with slot 2 to boost. You start with 64 rockets in slot 2. When you have fewer than 32, the plugin tops the stack back up to 64 within ten ticks. It leaves occupied slots and existing gear alone.

## Report a map issue

Stand near the issue and type `/report <message>`, for example `/report The library entrance is blocked`. Each report adds one line to `plugins/Madison/reports.txt` with the UTC timestamp, player name, world, block coordinates and message.

## How it works

The data pack always runs the fountains. Every ten ticks the plugin sets the `#paper` score in `madison.nav` to 30. While this score is positive the pack counts it down and skips its navigation and flight functions. When modes change, only tagged Madison maps and books are replaced.

Rust renders north-up layers at 4, 8 and 16 metres per pixel and a fixed 32-metre city view. It exports the palette bytes, legend overlays, four-metre street grid, room bounds and validated destinations alongside the save. The plugin reads these once at startup. A contextual Paper renderer shares one persistent map ID across players. It updates changed pixels when the viewport moves and uses a native map cursor for heading. The four framed map panels remain vanilla maps.

Run `./gradlew test` here for projection tests. Set `MADISON_ATLAS` to the absolute path of a generated world's `madison/` folder and use `./gradlew test --rerun-tasks` to also check every destination at each zoom level.
