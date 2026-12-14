# cliamp-plugin-led-burst

![led-burst visualizer in cliamp](assets/preview.png)

A stereo LED matrix visualizer for [cliamp](https://cliamp.stream) - bars burst outward from a centered divider in classic green / yellow / red tiers, with peak-hold dots that hang briefly before decaying. Sibling of [block-burst](https://github.com/AlexZeitler/cliamp-plugin-block-burst), [vu-meter](https://github.com/AlexZeitler/cliamp-plugin-vu-meter), and [reverb](https://github.com/AlexZeitler/cliamp-plugin-reverb).

## Install

The repository ships two builds of the same visualizer:

| cliamp | File | Language |
|--------|------|----------|
| 3.x | `led-burst.wasm` | Rust, compiled to WebAssembly |
| 2.5 | `led-burst.lua` | Lua |

Both draw the same matrix, see [How it works](#how-it-works) for the one difference. cliamp 3 does not load Lua plugins, and cliamp 2.5 does not load WebAssembly plugins.

### cliamp 3

```sh
cliamp plugins install AlexZeitler/cliamp-plugin-led-burst
```

The installer shows the SHA-256 and the permissions of `led-burst.wasm` and asks for your approval. The plugin needs no permissions. Then start cliamp and press `v` to cycle visualizers until `led-burst` appears, or start it directly:

```sh
cliamp --visualizer led-burst
```

To pin a specific version:

```sh
cliamp plugins install AlexZeitler/cliamp-plugin-led-burst@v2.0.0
```

Remove with:

```sh
cliamp plugins remove led-burst
```

### cliamp 2.5

```sh
cliamp plugins install AlexZeitler/cliamp-plugin-led-burst
```

Then start cliamp and press `v` to cycle visualizers until `led-burst` appears.

To pin a specific version:

```sh
cliamp plugins install AlexZeitler/cliamp-plugin-led-burst@v1.0.0
```

Remove with:

```sh
cliamp plugins remove led-burst
```

## Tuning

### cliamp 3

The settings are constants and functions in `src/lib.rs`. The installed `.wasm` file is compiled. Change the source, then build and install your own file. The build needs Rust with the WebAssembly target (`rustup target add wasm32-unknown-unknown`).

```sh
cliamp plugins build .
cliamp plugins install ./led-burst.wasm
```

| What | Where | Effect |
|------|-------|--------|
| Color thresholds | `tier_color()` | Where bright green flips to green, green to yellow, yellow to red. Values are normalized distance from center (0..1). |
| LED glyphs | `LED_ON`, `LED_OFF`, `PEAK` | Try `●`/`·`, `▮`/`▯`, or `█`/` ` for different looks. |
| Spacing | `GAP` | `" "` for the standard matrix gap, `"  "` for an airier layout, `""` for a solid bar. |
| Density | `n_leds = ((cols - 3) / 4)` | Lower the divisor (`/ 3`) for a denser matrix, raise (`/ 5`) for sparser. |
| Peak hold | `PEAK_HOLD` | Number of frames the peak hangs before decaying. |
| Peak decay | `PEAK_DECAY` | Per-frame decay rate after the hold expires. |

### cliamp 2.5

The plugin is a single Lua file. Edit `~/.config/cliamp/plugins/led-burst.lua` after installing if you want to customize:

| What | Where | Effect |
|------|-------|--------|
| Color thresholds | `tierColor()` | Where green flips to yellow, yellow to orange, orange to red. Values are normalized distance from center (0..1). |
| LED glyphs | `LED_ON`, `LED_OFF`, `PEAK` | Try `●`/`·`, `▮`/`▯`, or `█`/` ` for different looks. |
| Spacing | `GAP` | `" "` for the standard matrix gap, `"  "` for an airier layout, `""` for a solid bar. |
| Density | `nLeds = math.floor((cols - 3) / 4)` | Lower the divisor (`/ 3`) for a denser matrix, raise (`/ 5`) for sparser. |
| Peak hold | `(frame - (peakFrame[row] or 0)) > 6` | Number of frames the peak hangs before decaying. |
| Peak decay | `pk - 0.035` | Per-frame decay rate after the hold expires. |

## How it works

cliamp gives visualizer plugins a `bands` table of 10 mono spectrum values (0.0 to 1.0) per frame, plus the current frame counter and the panel dimensions. `led-burst` spreads those 10 bands evenly across the available rows and, for each row, renders an LED bar growing outward from the center divider on both sides. The horizontal position of each cell within its half determines its color tier, and a per-row peak tracker draws a single marker at the highest point reached, decaying slowly back down.

The visualization is symmetric (left and right halves mirror) because the `bands` table is mono - the mirroring is decorative, not stereo.

The matrix is at most 10 rows high, one per band. The cliamp 3 build centers it vertically in a taller panel, for example in fullscreen mode. The cliamp 2.5 build draws it at the top of the panel.

The colors are ANSI 16-color codes, so the terminal theme supplies the actual RGB values. The cliamp 3 build returns each frame as text with ANSI escapes rather than as a cell buffer, because the cell buffer sets an explicit background color on every cell. The text keeps the terminal's own background.

## Requirements

- cliamp 3 for `led-burst.wasm`, or cliamp 2.5 for `led-burst.lua`
- A terminal with ANSI color support

## Related plugins

- [AlexZeitler/cliamp-plugin-block-burst](https://github.com/AlexZeitler/cliamp-plugin-block-burst) - Nested LED pyramid where each tier responds to a different frequency range.
- [AlexZeitler/cliamp-plugin-vu-meter](https://github.com/AlexZeitler/cliamp-plugin-vu-meter) - Ten analog-needle VU meters, one per spectrum band, drawn with sub-pixel braille.
- [AlexZeitler/cliamp-plugin-reverb](https://github.com/AlexZeitler/cliamp-plugin-reverb) - Horizontal LED matrix inspired by vintage HiFi reverberation graphic displays, with quad-symmetric bars pulsing outward.

## License

MIT - see [LICENSE](LICENSE).
