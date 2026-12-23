# Compare Madison builds

Use this to check a change from the same street corner at the same time of day. The camera runs Minecraft with a hidden, non-focusable SDL window. It needs a logged-in macOS graphics session. It checks the window flags every client tick and exits if it gets focus or becomes visible.

The launcher uses Python 3.9 or newer and Prism Launcher’s cached **26.3 Fabric** instance with Fabric API and the `java-runtime-epsilon` JDK. Launch that profile normally once to populate the cache. Supply `--prism` or `--instance` for a different Prism directory or instance name. The helper uses a temporary copy of the save and loads only Fabric API and the camera mod. It leaves the profile, its settings, shaders and the original world alone.

## Run a comparison

From the repository root, supply two generated saves and fresh output paths.

```sh
mkdir -p dist/review
cat scripts/review/cameras.txt scripts/review/details.txt > dist/review/views.txt
python3 scripts/review/capture.py "Old Madison" dist/review/before --cameras dist/review/views.txt
python3 scripts/review/capture.py "New Madison" dist/review/after --cameras dist/review/views.txt
python3 scripts/review/compare.py dist/review/before dist/review/after dist/review/index.html
```

Open `dist/review/index.html` locally. Drag the divider to compare. Keep both image folders beside the page. Each capture saves the PNGs, a normalized `shots.txt` and the client log. Check any views flagged for unfinished terrain. Matching cameras keep the framing consistent, though clouds, particles and animated blocks can still vary.

## Pick a view

Without options the camera uses [cameras.txt](cameras.txt). The [details](details.txt) include the museum, side yards, a bus stop and an alley. For a longer street-level review, use `--cameras scripts/review/neighborhood.txt`. The [neighborhood tour](neighborhood.txt) visits the Orpheum and State Street shops, residential gardens, the museum rooftop, James Madison Park, Leopold’s and apartment windows after dark.

The [detours](detours.txt) cover MacTaggart’s, Madtown Wash, Brittingham Community Garden, Station One, backyard clotheslines and neighborhood book exchanges. Use `--cameras scripts/review/detours.txt` to repeat those views.

The [Bedford stills](bedford.txt) follow the evening walk from West Washington past Campus Hardware, Echo Tap and WORT to the Brittingham Boathouse. Repeat them with `--cameras scripts/review/bedford.txt`.

The [King Street stills](king.txt) look up and down the hill, then turn onto East Wilson. The final views check the same window and tree changes away from King. Use `--compact` for a smaller window or `--render-distance 24` to check a long view. The default is 16 chunks. Keep the render distance identical between saves. The comparison tools read it from `distance.txt` and assume 16 for older captures.

Each row gives a unique filename stem, X, **eye height Y**, Z, yaw, pitch and clock ticks. Match a standing player by adding 0.5 to block X and Z and 1.62 to the feet Y.

```text
square 689.5 80.62 -273.5 -41 -16 12900
```

Use `--atlas` to check every teleport in a generated world. This example queues afternoon, sunset, blue hour and midnight at all 60 destinations. It can take several minutes and hundreds of megabytes. A moved teleport changes the viewpoint, so use a fixed camera list for comparisons across that change.

```sh
python3 scripts/review/capture.py "New Madison" dist/review/atlas --atlas 8600 12000 12900 18000
```

## Capture a walk

Use `--moves` to save numbered PNG sequences. The [Bedford walk](bedford-moves.txt) has twelve shots totaling 1,141 frames. The [matching stills](bedford.txt) cover the same walk from West Washington Avenue to Monona Bay.

```sh
python3 scripts/review/capture.py "New Madison" dist/review/walk --moves scripts/review/bedford-moves.txt
```

Each row starts with a unique filename stem, frame count (2–9,999) and clock ticks (0–23,999). Follow those with the starting and ending eye poses, each given as X, eye Y, Z, yaw and pitch.

```text
echo 108 13000 137.716 65.62 524.299 -135.045 -4 146.5 65.62 523.5 -159 -4
```

The spectator stays at the middle pose to load nearby chunks. The camera includes both endpoints and turns through the shorter angle. A single row moves in a straight line. For a bend, a change in grade or a glance into a window, add intermediate eye positions beneath that row. Each starts with `+` and a frame index strictly between 0 and the last index. The camera interpolates smoothly through the poses in order.

```text
corner 81 13100 983.5 80.62 -180.5 -73 -5 995.5 79.62 -179.5 -50 -4
+ 28 987.5 80.62 -179.5 -52 -5
+ 56 991.5 80.12 -179.5 -30 -2
```

Keep each shot short and clear of walls and trees. The camera can pass through obstacles. On a 2× Retina display the 640×360 window produces 1280×720 frames. Check `client.log` for the actual dimensions and `moves.txt` for the normalized camera rows.

The [King Street walk](king-moves.txt) follows the grade past the Majestic, crosses Doty and looks into Tempest. To compare movement, repeat the same path in both saves. With FFmpeg on your path, `film.py` writes a silent 24 fps movie in shot order. With `--before`, each frame contains both builds side by side. The earlier save appears on the left.

The [streetlife walk](streetlife-moves.txt) takes 21 seconds at 24 fps. It passes the Chamberlin stairs, Regent shops, Orchard laundry and Meriter drop-off. Use `--moves scripts/review/streetlife-moves.txt --render-distance 10` for both captures. The earlier Meriter canopy is solid, so the last shot stops short of the entrance.

```sh
python3 scripts/review/capture.py "Old Madison" dist/review/old-walk --moves scripts/review/king-moves.txt
python3 scripts/review/capture.py "New Madison" dist/review/new-walk --moves scripts/review/king-moves.txt
python3 scripts/review/film.py dist/review/new-walk dist/review/king.mp4
python3 scripts/review/film.py dist/review/new-walk dist/review/paired.mp4 --before dist/review/old-walk
```

To make a single clip from `echo-0000.png` through `echo-0107.png`, use FFmpeg at your preferred playback rate. At 24 frames per second this shot lasts 4.5 seconds.

```sh
ffmpeg -framerate 24 -start_number 0 -i 'dist/review/walk/echo-%04d.png' \
  -c:v libx264 -crf 18 -pix_fmt yuv420p -movflags +faststart dist/review/echo.mp4
```

## Check Little Free Libraries

```sh
python3 scripts/review/capture.py "New Madison" dist/review/libraries --books scripts/review/books.txt
```

Each [book row](books.txt) gives a unique filename stem, the shelf's integer block X, Y and Z, and the direction its front faces (`north`, `east`, `south` or `west`). The camera moves three blocks in front of the shelf.

```text
the-eighth-key 752 77 -409 south
```

The integrated server checks the shelf's facing and looks for a book, a signed book and a writable book in that order. The middle book must have a title, Madison as its author and two nonblank resolved pages. Check `books.json` for the actual text. The camera opens a copy in the vanilla reader and saves `name.png` and `name-page2.png`. Inspect both for clipped lines or use the comparison viewer above. A missing image or failed book check makes the command fail.

## Inspect everyday streets

Use [campus.txt](campus.txt) for the campus, roads and parcel comparisons at 12 chunks. For the 40 street and worksite views, capture both saves with `--cameras scripts/review/grades.txt --survey --compact --render-distance 10`. The [camera list](grades.txt) includes the original survey IDs in comments. Run the walk audit as well to check 296 pavement heights on the exported streets.

The [48 streetlife views](streetlife.txt) cover shop windows, apartments, campus rooms, sidewalks, roofs and the yard behind Ogg Hall. Use `--cameras scripts/review/streetlife.txt --survey --compact --render-distance 10`. Each survey numbers its own locations. Check the coordinates before matching a survey ID to a saved image.

For a new random sample, export walkable landing heights from a fresh save. Use fresh output paths and add previous shot manifests after `--exclude` when available.

```sh
mkdir -p dist/survey
MADISON_WALK_GRID=dist/survey/feet.bin cargo run --release --bin audit -- "Minecraft Madison" 10 --walks
python3 scripts/review/survey.py dist/survey/feet.bin dist/survey/list --exclude dist/review/after/shots.txt
python3 scripts/review/capture.py "Minecraft Madison" dist/survey/client --cameras dist/survey/list/cameras.txt --survey --compact --render-distance 8
```

The default seed samples 400 sites at least 74 metres apart, excluding the main showcase blocks and positions within 66 metres of known cameras and teleport destinations. Half are pedestrian views, one fifth are raised views and the rest look down across roofs. The nearest street in `locations.tsv` is a locator. Parking structures and interior passages can also be reachable. The sample is biased toward paved places and cannot measure the proportion of defects across the whole map.

Survey capture shortens the wait between stills while retaining the renderer check. Look for trees in front of the lens and missing chunks after long jumps. Revisit obstructed views before drawing conclusions. To make the optional offline map, put a north-up JPEG of the save overview in `dist/survey/map.jpg`. Write review rows in `checks/r01.tsv` through `checks/r10.tsv` beneath the survey directory. Each row contains tab-separated ID, priority (high, medium, low, ok or retake), topic, observation and suggestion without a header. Run `python3 scripts/review/survey_report.py dist/survey`. Optional corrected observations in `checks/editor.tsv` use the same format. Supplemental photos in `retakes` use the same IDs and `checks/alternates.tsv`. Matched follow-ups in `revisit` use identical camera poses and render distance, with optional ID and assessment rows in `checks/status.tsv`.

## Offline tests

Run the parser and gallery tests without launching the game.

```sh
python3 -m unittest discover -s scripts/review
```
