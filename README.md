# Halidom

A third-person adventure in a volcanic refuge, built with Rust and Bevy 0.16.1. The campaign spans six chapters, 26 objectives and four combat encounters. It starts with a fall from the sky and ends with the pilot's memory returning. You can keep exploring after the ending.

![In-game view from the road to the temple](docs/linux.png)

## Play

On the browser title screen choose **Enter the caldera**. Native starts with the fall. Press any key to skip it. Follow the floating gold diamond to Brother Eno on the village road. Press E within four metres. If a building blocks the route, open the local map to find the side streets. The distance shown is straight-line distance.

| Input | Action |
| --- | --- |
| WASD | Walk relative to the camera |
| Left Shift | Fast traversal |
| Left mouse drag | Orbit and tilt |
| Left and right arrows | Turn camera |
| E | Interact with the current objective |
| F | Hear a passing villager's story |
| Space | Send a close-range pulse during combat |
| Tab | Open or close the map and pause movement and combat |
| R on map | Switch between the local area and the island outdoors |
| L | Restore the last completed objective |
| M | Pause or resume the music |
| H | Hide or show the quest panel and objective marker |

The map shows the player in white and the objective in gold. North is up. Underground, follow the cyan lights and take the side corridors at the crossing. During combat, back away during a windup and return to pulse range when the attack ends. Defeat restarts that encounter.

After every objective the game writes one checkpoint to `halidom.sav` in the native working directory or to browser local storage on the current origin. New sessions start with the opening. Press L to continue **before** completing the first objective again, as the next autosave replaces your previous checkpoint.

## Native build
If using a packaged Linux build, unpack the directory and run `sh play-linux.sh` inside it. The build targets x86-64 Linux. For the packaged browser version, unpack and run `python -m http.server 8137 --bind 127.0.0.1` in the folder containing index.html. Open port 8137 on localhost in a WebGL 2 browser.


Use Rust 1.89.0 and Cargo with the checked-in lockfile. Linux needs X11, Vulkan, pkg-config and ALSA development libraries. On Debian the latter are in `libasound2-dev`. For a silent build without ALSA, add `--no-default-features`.

```sh
cargo test --locked
cargo run --locked
```

For play on hardware with a GPU, `cargo run --locked --release` trades longer compilation for faster execution. Headless software graphics can take considerable time to compile shaders and run well below real time.

## Browser build

Use a desktop browser with WebGL 2. Serve the resulting directory at the root of an HTTP server.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
tools/web.sh
python -m http.server 8137 --bind 127.0.0.1 -d target/site
```

This is a development build. The Wasm module alone is about 100 MiB. The title screen lets the browser compile it before entering the game. Native adds HDR bloom, 4× MSAA, a longer woodland draw distance and an extra shadow cascade. WebGL uses a 1024-pixel shadow map and disables MSAA. A hardware GPU is recommended on both platforms. On software renderers the first village frame can take over a minute.

## Art and rendering

The village approach is the main lighting study. Press H to frame the scene without objectives. Drag to move the sun behind roofs and branches. The sky dome and directional light line up with a screen-space light shaft pass in `src/optics.rs` and `assets/shaders/sunlight.wgsl`. It integrates bright pixels along the path toward the projected sun. Bright surfaces can also scatter light, and the effect fades as the sun leaves the frame. The pass is based on Bevy’s custom post-processing example under the MIT license in `docs/Bevy-MIT.txt`.

Buildings use UV projections into a shared stone, tile, timber and plaster atlas. The renderer assigns materials by glTF name, derives a normal map from the paving image at load time and scatters groves across the height field. Oak foliage combines modeled branches with alpha-tested leaf clusters. The clothes, hair and anatomy are procedural meshes. The cloak and scarf move around shoulder pivots without cloth simulation.

The north road passes through wooded terraces behind the temple. The terrain mesh, collision checks and map use the same height function. Rock columns and plants are decorative. Bracken renders within 48 metres of the camera. The lamps combine emissive panes and warm point lights. The hero’s plait, rivets, embroidery and folded scarf are modeled in Blender.

## Project guide

- `src/landscape.rs` generates the terrain, places structures, and handles travel on the surface and below ground. `src/atlas.rs` samples the same terrain and collision functions.
- `src/main.rs` handles lighting, the orbit camera, movement and the hero's walking cycle. `src/fall.rs` animates the opening.
- `src/campaign.rs` defines objectives, transitions and checkpoints. `src/adventure.rs` handles encounters, NPCs and lighting changes. Its tests search for walkable routes to each objective, simulate combat and validate checkpoint restoration.
- To regenerate the Blender meshes, run `blender -b -P tools/models.py`, `blender -b -P tools/district.py`, `blender -b -P tools/people.py`, `blender -b -P tools/outdoors.py` and `blender -b -P tools/botany.py` from the project root using Blender 4.3.2. These scripts replace the generated GLBs.
- `python tools/score.py` regenerates the music and cues with NumPy and FFmpeg. `src/sound.rs` handles playback.
- The title illustration, clouds, oak foliage, architectural atlas, meadow and paving textures were generated for Halidom. The illustration is concept art. Screenshots in this document come from the game. Open Sans is distributed under Apache 2.0. See `assets/OpenSans-LICENSE.txt`.

![Inside the facility in an earlier build](docs/lab.png)

## Current scope

The campaign condenses the story into a linear sequence. Townspeople follow short routes and offer dialogue. Changes from day to night, food and medicine deliveries, and attacks follow story events. The population, economy, surveillance, and laws are not independently simulated. The settlement has exterior buildings, and the facility uses a central gallery with branches. Some scenery has no collision. The art uses stylized geometry, simple joint animation and a small set of recurring characters. There is no voice acting or multiplayer.
