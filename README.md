# Minecraft Madison

Madison, Wisconsin, recreated at 1:1 scale in Minecraft Java 26.3. Walk from Camp Randall through the UW campus, follow the shore of Lake Mendota to the Terrace, then take State Street up to the Capitol.

Each block represents one metre. The map covers a one-mile radius around Bassett and West Johnson, with a westward extension for Camp Randall and the Field House.

[60 places to visit](PLACES.md) · [Play](#play) · [Installation](#installation) · [Build from source](#build-from-source)

## Play

Join `madison.fallow.dev` in Minecraft Java 26.1–26.4.1. Version 26.3 is recommended.

## Gallery

<p align="center">
  <a href="docs/images/camp-randall.jpg"><img src="docs/images/camp-randall.jpg" width="49%" alt="Camp Randall Stadium from the south end zone, looking toward the Badgers scoreboard"></a>
  <a href="docs/images/memorial-union.jpg"><img src="docs/images/memorial-union.jpg" width="49%" alt="Memorial Union Terrace from Lake Mendota"></a>
  <br>
  <a href="docs/images/chazen.jpg"><img src="docs/images/chazen.jpg" width="49%" alt="Afternoon light under the Chazen Museum of Art’s glass bridge"></a>
  <a href="docs/images/rotunda.jpg"><img src="docs/images/rotunda.jpg" width="49%" alt="Looking up through the galleries of the Wisconsin State Capitol rotunda"></a>
  <br>
  <a href="docs/images/capitol.jpg"><img src="docs/images/capitol.jpg" width="49%" alt="Wisconsin State Capitol at sunset above the trees of Capitol Square"></a>
</p>

## Installation

[Build the world from source](#build-from-source) or extract a locally built world ZIP. Move the entire `Minecraft Madison/` folder into `saves/` so the path is `saves/Minecraft Madison/level.dat`.

Open **Minecraft Madison** in Singleplayer with Java Edition 26.3. Keep the bundled data pack enabled. Select slot 9 and right-click to open **Madison Teleports**.

### Hosting a server

The same source build works in singleplayer and on a server. Keep the bundled data pack and the `madison/` folder together. On Paper, the optional [Madison plugin](plugin/README.md) adds a scrolling atlas, personal time controls and destination search. Try `/go 711 State St`, `/go Camp Randall` or `/go terrace`. Each visit starts at blue hour. Use the book or `/playertime sunset` to change your view.

Stop the Java 26.3 server. Copy the entire world folder beside `server.properties` so the path is `Minecraft Madison/level.dat`. Keep the existing server world backed up. Set these properties and restart.

```properties
level-name=Minecraft Madison
gamemode=adventure
force-gamemode=true
difficulty=peaceful
online-mode=true
```

Adventure mode supplies an elytra and refills fireworks. Players can join with a vanilla client. The world defaults to Creative in singleplayer.

## Build from source

Linux or macOS, Rust 2024 edition, Cargo, Bash, curl, jq and file.
Allow about 1 GB of downloads, 6 GiB of available RAM and 150 MiB per save.

```sh
bash scripts/fetch.sh
cargo run --release --locked -- "Minecraft Madison"
```

Run from the repo root. Inputs are cached in `data/`. Use a new output directory for each build.

## Tests

Run `cargo test --locked` without downloading map data. After fetching the data, run the data-dependent checks and audit the generated save before opening it in Minecraft.

```sh
cargo test --release --locked -- --ignored --test-threads=1
cargo run --release --locked --bin audit -- "Minecraft Madison" 30 --walks
```

To build a release after fetching the data, run `bash scripts/release.sh` with Java 25, zip and unzip installed. It tests the extracted world and builds the matching Paper plugin in `dist/release/`.

## Data and license

The Rust generator is licensed under the [MIT License](LICENSE). The underlying datasets retain their own licenses.

The Rust generator combines OpenStreetMap, USGS LiDAR, aerial imagery and city and campus GIS.
Landmark modules add detail to the procedural buildings. Survey dates vary. Interiors, traffic and some rooflines are approximate.

[Sources and credits](SOURCES.txt) · [Building references](references/buildings.tsv)

Map data © OpenStreetMap contributors, [ODbL](https://www.openstreetmap.org/copyright).
