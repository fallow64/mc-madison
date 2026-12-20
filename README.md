# Minecraft Madison

A summer afternoon in Madison, Wisconsin, recreated at 1:1 scale in Minecraft Java 26.3. Walk from Camp Randall through the UW campus, follow the shore of Lake Mendota to the Terrace, then take State Street up to the Capitol.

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

- **From a release** — [Download the world ZIP](https://github.com/fallow64/mc-madison/releases/download/v0.0.1/minecraft-madison-0.0.1.zip) and extract it into your Minecraft instance’s `saves/` directory.
- **From source** — [Build the world](#build-from-source), then move the generated `Minecraft Madison/` folder into `saves/`.

Open **Minecraft Madison** in Singleplayer.

### Hosting a server

The same source build works in singleplayer and on a server. For the plugin, build from source because the v0.0.1 ZIP predates the atlas assets. Keep the bundled data pack and the `madison/` folder together. On Paper, the optional [Madison plugin](plugin/README.md) adds a scrolling atlas, nearby places and destination pins.

Stop the Java 26.3 server. Extract the entire world beside `server.properties` so the path is `Minecraft Madison/level.dat`. Keep the existing server world backed up. Set these properties and restart.

```properties
level-name=Minecraft Madison
gamemode=adventure
force-gamemode=true
difficulty=peaceful
online-mode=true
```

Adventure mode supplies an elytra and refills fireworks. Players can join with a vanilla client. The world defaults to Creative in singleplayer.

## Build from source

Linux, Rust 2024 edition, Cargo, Bash, curl, jq, file and GNU coreutils.
Allow about 1 GB of downloads, 6 GiB of available RAM and 150 MiB per save.

```sh
bash scripts/fetch.sh
cargo run --release --locked -- "Minecraft Madison"
```

Run from the repo root. Inputs are cached in `data/`. Use a new output directory for each build.

## Tests

Run `cargo test --locked` without downloading map data. After fetching the data, run the three geographic checks and audit the generated save before opening it in Minecraft.

```sh
cargo test --release --locked -- --ignored
cargo run --release --locked --bin audit -- "Minecraft Madison" 30 --walks
```

## Data and license

The Rust generator is licensed under the [MIT License](LICENSE). The underlying datasets retain their own licenses.

The Rust generator combines OpenStreetMap, USGS LiDAR, aerial imagery and city and campus GIS.
Landmark modules add detail to the procedural buildings. Survey dates vary. Interiors, traffic and some rooflines are approximate.

[Sources and credits](SOURCES.txt) · [Building references](references/buildings.tsv)

Map data © OpenStreetMap contributors, [ODbL](https://www.openstreetmap.org/copyright).
