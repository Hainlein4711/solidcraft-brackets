# Brackets for SolidCraft

![Brackets overview](images/workshop-card.png)

Parametric mounting brackets and clamps for [SolidCraft](https://solidcraft.io/): gusseted and slotted L-brackets, 3-axis inside corner braces, T/L/straight joining plates, heavy-duty shelf brackets, round pipe and rectangular beam U-saddle clamps, Z-offset step brackets, 35 mm TH35 DIN-rail snap-on clips, desk-edge C-clamps with a captive nut, closing pipe clamps for one or two pipes, and hinged angle brackets.

**Requires SolidCraft 0.68.0 or newer.** If the install fails, update SolidCraft first.

## Install

1. **SolidCraft Workshop:** Open Brackets on [SolidCraft Workshop](https://workshop.solidcraft.io) and click **Open in SolidCraft**.
2. **Or Install from URL:** In SolidCraft choose **Preferences › Plugins › Install from URL…** and enter:
   ```text
   Hainlein4711/solidcraft-brackets
   ```

The plugin requests no folder access, no command groups, and no network permissions.

## Tools

| Tool | Description |
|---|---|
| `brackets.l-bracket` | Parametric L-bracket with `none`/`center`/`double` gussets, 1–3 holes per leg, optional adjustment slots, and countersinks. |
| `brackets.hinge-bracket` | Hinged angle bracket: two screw-down legs that turn about an `M3`–`M8` or `#6-32`–`1/4-20` bolt from 0° to 180° and lock when it is tightened; optional adjustment slots. |
| `brackets.corner-brace` | 3-axis inside corner brace with optional 45° stiffening rib and countersunk mounting holes. |
| `brackets.t-plate` | Flat T-plate, L-plate, or straight mending plate with 1–3 holes per arm, optional slots, and countersinks. |
| `brackets.shelf-bracket` | Heavy-duty shelf/wall support bracket with a diagonal brace, screws beside it, and countersinks or adjustment slots. |
| `brackets.u-saddle` | Round pipe or rectangular beam U-saddle clamp with mounting flanges and bolt holes. |
| `brackets.pipe-clamp` | Closing two-part pipe clamp: a cap bolts onto a base with captive `M3`–`M8` or `#6-32`–`1/4-20` nuts; screw flanges, one screw under the pipe, or no mount. |
| `brackets.double-pipe-clamp` | Joins two pipes of any two sizes from 6 to 100 mm, side by side with three bolts or crossed at 90° with four. |
| `brackets.z-offset` | Z-offset step bracket with optional corner stiffening ribs and 1–2 holes per flange. |
| `brackets.din-rail` | 35 mm EN 60715 (TH35) DIN-rail snap-on mounting clip with a fixed hook, a spring latch and a release tab, for rail flanges 1.0 to 1.5 mm thick. |
| `brackets.desk-clamp` | Printable C-clamp for a desk or shelf edge: `M6`, `M8`, `1/4-20`, or `5/16-18` clamping bolt through a captive hex-nut pocket in the bottom jaw, and a screw plate or round boss on the top jaw. |
| `brackets.edit-last` | **Edit Last Part** — Reopens the dialog of the last created bracket or clamp pre-filled with its previous parameters. |

### DIN-rail clip

Hook the clip over the upper edge of the rail and press its lower edge on until the latch clicks. To take it off, press the release tab towards the plate. The clip covers the middle of the mounting plate, so the two screws sit above and below it: with the default 0.25 mm clearance and 4.2 mm holes the hole spacing must be at least 51.9 mm. A hole diameter of 0 leaves the holes out and allows plates down to 44 mm.

### Desk clamp

The clamp is modelled lying on its side, as it prints: X runs from the spine onto the board, Y is up in use, Z is the clamp width. The nut slides into its pocket from the side, so the pocket needs no supports.

| Field | Default | Range | What it does |
|---|---|---|---|
| `max_opening` | 40 mm | 10–100 | Thickest board it takes: the gap between the jaws. |
| `min_thickness` | 15 mm | 3–95 | Thinnest board it must still grip; less than `max_opening`. Sets the recommended bolt length. |
| `jaw_depth` | 40 mm | 20–120 | How far the jaws reach onto the board. The bolt sits halfway along. |
| `width` | 30 mm | 15–100 | Clamp width. |
| `thickness` | 6 mm | 3–15 | Spine and top jaw thickness, and the wall above and below the nut. |
| `bolt` | `m8` | `m6`, `m8` | Clamping bolt: M6 nut 10 mm across flats, 5.2 mm high, 6.6 mm hole; M8 nut 13 mm, 6.8 mm, 9.0 mm hole. |
| `clearance` | 0.3 mm | 0–1 | Added on each side of the nut pocket and to the bolt hole. |
| `mount` | `plate` | `plate`, `boss`, `none` | On the top jaw: a plate reaching back past the spine with two holes countersunk from below, or a round boss as wide as the clamp with a blind hole. |
| `mount_size` | 30 mm | 5–80 | Plate length behind the spine, or boss height. |
| `mount_hole` | 5 mm | 2–12 | Plate or boss hole diameter. |
| `countersink` | on | | Countersink the plate holes. |

The width must fit the nut pocket (at least 19.8 mm for M8 and 16.3 mm for M6 at 0.3 mm clearance), and the jaw depth must clear it by 3 mm on each side. The reply names the bolt and the stock bolt length that reaches from the board at `max_opening` down to `min_thickness`; put a pad on the bolt tip so it does not mark the board.

### Closing pipe clamp

Builds two bodies, `Pipe clamp base` and `Pipe clamp cap`, in their closed position around the pipe. The nuts slide into the base from the side, so the clamp opens and closes from the front while the base stays on the wall. Both halves print flat as they are, without supports.

| Field | Default | Range | What it does |
|---|---|---|---|
| `pipe_diameter` | 25 mm | 6–160 | Outer diameter of the pipe. |
| `liner` | 0 mm | 0–5 | Thickness of a rubber strip around the pipe; the bore grows by this much on each side. |
| `gap` | 2 mm | 0.5–4 | Space between the halves, so the bolts grip the pipe before the halves meet. |
| `width` | 20 mm | 10–80 | Clamp width along the pipe. |
| `thickness` | 5 mm | 3–15 | Ring wall, ears and flanges. |
| `bolt` | `m5` | `m3`, `m4`, `m5`, `m6`, `m8` | The two clamping bolts and their nuts. |
| `clearance` | 0.3 mm | 0–1 | Added on each side of the nut pockets, to their height and to the bolt holes. |
| `mount` | `flange` | `flange`, `center`, `none` | Two screws on flanges, one screw sunk below the pipe, or a loose clamp. |
| `standoff` | 8 mm | 3–100 | Distance from the wall to the pipe (or its liner). |
| `flange_length` | 18 mm | 10–60 | Flange length on each side. |
| `mount_hole` | 4.5 mm | 2.5–12 | Mounting screw hole; the head may be twice as wide. |
| `countersink` | on | | Countersink the flange holes. |

The reply names the bolt length to buy. With a mount, `standoff` must leave room so that these bolts never reach the wall.

### Double pipe clamp

Joins two pipes, which may differ in size. It has no wall mount; use the closing pipe clamp for that.

- **Side by side:** two bodies, `Double clamp base` and `Double clamp cap`, with one bolt between the pipes and one on each side. The nuts slide into the base from the side. Both halves print flat as they are.
- **Crossed at 90°:** four square halves, two around each pipe, held by four bolts through the whole stack. The nuts sit in pockets behind pipe 1. Every half prints with its pipe upright and without supports; the print layout places them that way.

| Field | Default | Range | What it does |
|---|---|---|---|
| `arrangement` | `parallel` | `parallel`, `crossed` | Pipes side by side, or crossed at 90°. |
| `pipe_diameter_1`, `pipe_diameter_2` | 25 mm | 6–100 | Outer diameters of the pipes. |
| `spacing` | 0 mm | 0–300 | Side by side only: distance between the pipe axes; 0 takes the smallest that leaves room for the bolt. |
| `liner` | 0 mm | 0–5 | Thickness of a rubber strip around each pipe. |
| `gap` | 2 mm | 0.5–4 | Space between the halves, so the bolts grip the pipes before the halves meet. |
| `thickness` | 5 mm | 3–15 | Wall around the pipes and, when crossed, between them. |
| `width` | 20 mm | 10–80 | Side by side only: clamp width along the pipes. A crossed clamp is as wide as its bolts need. |
| `layout` | `assembled` | `assembled`, `print` | Crossed only: around the pipes, or all halves upright next to each other. |
| `bolt` | `m5` | `m3`, `m4`, `m5`, `m6`, `m8` | Clamping bolts and their nuts. |
| `clearance` | 0.3 mm | 0–1 | Added on each side of the nut pockets, to their height and to the bolt holes. |

The reply names the number and length of the bolts. A crossed clamp needs long ones: M5 × 70 mm for two 25 mm pipes. Combinations that need more than 180 mm are refused.

### Shelf bracket

The outer faces of the arms go against the wall and the shelf, and the screws go in from the inside. The brace runs along one side, so a screwdriver reaches every screw straight; the width must leave room for the screw heads beside it. Print the bracket lying on the side with the brace, without supports.

With `slotted`, both holes of the shelf arm and the wall hole near the corner become slots, and `slot_travel` (10 mm, 2–50) sets how far a screw can move. The outer wall hole stays round: put a screw into the slot, level the shelf, then lock it with a screw in the round hole, so the load cannot slide the bracket down. Slotted brackets have no countersinks; use pan-head screws or washers.

### Hinged angle bracket

Builds two bodies, `Hinge bracket leg A` and `Hinge bracket leg B`. Tighten the bolt to lock the angle, or use a lock nut and leave it slightly loose for a hinge that keeps moving. At 90° the two mounting faces meet in a sharp outer corner, so the bracket fits into an inside corner.

| Field | Default | Range | What it does |
|---|---|---|---|
| `leg_a`, `leg_b` | 50 mm | 20–200 | Leg lengths, measured from the outer corner at 90°. |
| `width` | 40 mm | 18–150 | Bracket width along the bolt. |
| `thickness` | 5 mm | 3–15 | Leg thickness. |
| `layout` | `assembled` | `assembled`, `print` | Assembled at `angle`, or both legs flat side by side for printing. |
| `angle` | 90° | 0–180 | Angle between the legs: 0° is folded, 180° is flat. |
| `bolt` | `m5` | `m3`, `m4`, `m5`, `m6`, `m8` | Hinge bolt; its nut sits in a pocket in the outer lug. |
| `clearance` | 0.3 mm | 0.1–1 | Between the lugs, on each side of the nut and added to the bolt hole. |
| `hole_diameter` | 4.5 mm | 2–12 | Mounting holes. |
| `holes_per_leg` | 2 | 1–3 | Holes across the width of each leg. |
| `slotted` | off | | Slots along the legs instead of round holes. |
| `slot_travel` | 8 mm | 2–50 | How far a screw can move in its slot. |
| `countersink` | on | | Countersink the holes on the inside of the legs; not with slots. |

For a hinge that prints in one piece without a bolt, use `pip-hinge` in the [FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit).

## In SolidCraft

![Brackets in SolidCraft](images/in-app.png)

### Preview (`v0.3.0`)

| Corner brace | T-plate | Shelf bracket | Desk clamp |
|---|---|---|---|
| ![Corner brace](images/corner-brace.png) | ![T-plate](images/t-plate.png) | ![Shelf bracket](images/shelf-bracket.png) | ![Desk clamp](images/desk-clamp.png) |

### New in `v0.4.0`

| Closing pipe clamp | Hinged angle bracket |
|---|---|
| ![Closing pipe clamp](images/pipe-clamp.png) | ![Hinged angle bracket](images/hinge-bracket.png) |

### New in `v0.5.0`

| Double pipe clamp, side by side | Double pipe clamp, crossed |
|---|---|
| ![Double pipe clamp, side by side](images/double-pipe-clamp-parallel.png) | ![Double pipe clamp, crossed](images/double-pipe-clamp-crossed.png) |

## Works well with

- **[Extrusion Kit](https://workshop.solidcraft.io/plugin/hainlein/extrusion-kit)** — Pair brackets with 2020/3030/4040 aluminum extrusion end caps, T-nuts, and cable clips.
- **[Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures)** — Mount electronics boxes on walls, desks, or 35 mm DIN rails.
- **[FDM Mounts & Hardware](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts)** — Add keyhole slots, magnet pockets, and zip-tie anchors to custom brackets.
- **[FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit)** — Add heat-set inserts, nut pockets, and check overhang angles before printing.
- **[Workshop Jigs](https://workshop.solidcraft.io/plugin/hainlein/workshop-jigs)** — Make a drilling template from the holes of your bracket.
- **[Bike & Vanlife](https://workshop.solidcraft.io/plugin/hainlein/bike-vanlife)** — Clamps and airline track fittings for bikes and campers.

## More plugins by hainlein

All free and open source:

- **Electronics:** [Enclosures](https://workshop.solidcraft.io/plugin/hainlein/enclosures), [Reference Parts](https://workshop.solidcraft.io/plugin/hainlein/reference-parts), [KiCad PCB Importer](https://workshop.solidcraft.io/plugin/hainlein/kicad-import), [OLED Mockup](https://workshop.solidcraft.io/plugin/hainlein/oled-mockup), [Rack Maker](https://workshop.solidcraft.io/plugin/hainlein/rack-maker), [Smart Home Mounts](https://workshop.solidcraft.io/plugin/hainlein/smarthome-mounts), [Fan & Airflow](https://github.com/Hainlein4711/solidcraft-fan-airflow)
- **Workshop:** [Extrusion Kit](https://workshop.solidcraft.io/plugin/hainlein/extrusion-kit), [Wall Mounts](https://workshop.solidcraft.io/plugin/hainlein/wall-mounts), [Tool Inserts](https://workshop.solidcraft.io/plugin/hainlein/tool-inserts), [Workshop Jigs](https://workshop.solidcraft.io/plugin/hainlein/workshop-jigs), [Joinery](https://workshop.solidcraft.io/plugin/hainlein/joinery), [Vac Adapter](https://workshop.solidcraft.io/plugin/hainlein/vac-adapter), [Cable Chain](https://workshop.solidcraft.io/plugin/hainlein/cable-chain)
- **3D printing:** [FDM Toolkit](https://workshop.solidcraft.io/plugin/hainlein/fdm-toolkit), [FDM Mounts & Hardware](https://workshop.solidcraft.io/plugin/hainlein/fdm-mounts), [Project Bundle Exporter](https://workshop.solidcraft.io/plugin/hainlein/project-bundle-export), [OpenSCAD Subset Importer](https://workshop.solidcraft.io/plugin/hainlein/openscad-import), [ArcWeave](https://workshop.solidcraft.io/plugin/hainlein/arcweave), [ArcWeave Exporter](https://workshop.solidcraft.io/plugin/hainlein/arcweave-export)
- **Hobby:** [Board Game Inserts](https://workshop.solidcraft.io/plugin/hainlein/boardgame-inserts), [Keyboard Plates](https://workshop.solidcraft.io/plugin/hainlein/keyboard-plates), [KLE Keyboard Plate Importer](https://workshop.solidcraft.io/plugin/hainlein/kle-import), [Camera Rig](https://workshop.solidcraft.io/plugin/hainlein/camera-rig), [Astro Mounts](https://workshop.solidcraft.io/plugin/hainlein/astro-mounts), [FPV Parts](https://workshop.solidcraft.io/plugin/hainlein/fpv-parts), [Model Rocketry](https://workshop.solidcraft.io/plugin/hainlein/rocketry), [Sim Rig](https://workshop.solidcraft.io/plugin/hainlein/sim-rig), [Bike & Vanlife](https://workshop.solidcraft.io/plugin/hainlein/bike-vanlife), [Hydro & Aqua](https://workshop.solidcraft.io/plugin/hainlein/hydro-aqua)

## Feedback

Found a bug or missing a bracket style? Leave a comment on the [SolidCraft Workshop page](https://workshop.solidcraft.io/plugin/hainlein/brackets) or open an issue on [GitHub Issues](https://github.com/Hainlein4711/solidcraft-brackets/issues). Every comment is read and answered.

## Build & Test

```sh
./build.sh
```

## Support

[![Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B.svg?logo=ko-fi&logoColor=white)](https://ko-fi.com/hainlein) [![Buy Me a Coffee](https://img.shields.io/badge/Buy%20Me%20a%20Coffee-support-FFDD00.svg?logo=buy-me-a-coffee&logoColor=black)](https://www.buymeacoffee.com/spookyger0)

Brackets is free and open-source (`MIT OR Apache-2.0`). If it saves you time or helps with your projects, you can optionally support its development on [Ko-fi](https://ko-fi.com/hainlein) or [Buy Me a Coffee](https://www.buymeacoffee.com/spookyger0).

## Licence

MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`).
