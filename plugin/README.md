# Madison for Paper

## Controls

| Action | Java | Bedrock |
|---|---|---|
| Open guide | Right-click the book in slot 9 | Select the compass in slot 9 |
| View atlas | Offhand map | Hold the map in slot 1 |
| Zoom | Right-click air with an empty main hand | Choose **Map zoom** in the guide |
| Fly in Adventure mode | Double-tap Jump | Double-tap Jump |

## Commands

| Command | Action |
|---|---|
| `/go <address, place or nickname>` | Teleport to a match or choose from results. Try `/go 711 State St` or `/go terrace`. |
| `/atlas` | Open the guide |
| `/atlas book` | Recover the book or compass |
| `/atlas map` | Recover the map |
| `/atlas zoom` | Cycle map scales |
| `/playertime <time>` | Set your view to `afternoon`, `sunset`, `blue_hour`, `midnight` or a tick from 0 to 23999 |
| `/report <message>` | Save a report with your coordinates in `plugins/Madison/reports.txt` |

## Install

Use Java 25, Paper 26.3 and a [generated world](../README.md#build-from-source). From the repository root, build and test the plugin against the world.

```sh
(cd plugin && MADISON_ATLAS="$PWD/../Minecraft Madison/madison" ./gradlew clean build)
```

1. Stop Paper and back up the current world. Copy the entire `Minecraft Madison/` folder beside `server.properties`. Keep the bundled data pack enabled.
2. Set these values in `server.properties`.

   ```properties
   level-name=Minecraft Madison
   gamemode=adventure
   force-gamemode=true
   difficulty=peaceful
   online-mode=true
   ```

3. Copy `plugin/build/libs/Madison.jar` into `plugins/`.
4. For Bedrock, install [Geyser-Spigot](https://geysermc.org/wiki/geyser/setup/) and [Floodgate](https://geysermc.org/wiki/floodgate/setup/). Set Geyser’s `java.auth-type` to `floodgate`.
5. Start Paper and check the log for `Loaded 60 places on atlas`.

Address search requires the world’s `madison/search.tsv`. To add aliases, edit `plugins/Madison/nicknames.tsv` using the [default format](src/main/resources/nicknames.tsv) and restart Paper.
