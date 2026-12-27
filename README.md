# Nice-plug CLAP Plugin Tutorial

A step-by-step tutorial for writing CLAP audio plugins in Rust using [nice-plug](https://crates.io/crates/nice-plug) (the maintained fork of nih-plug) and [Carla](https://kx.studio/Applications:Carla) as the test host.

## Structure

The tutorial is split into 8 self-contained step directories. Each step is a complete Cargo project that builds on the previous one:

| Step | Directory | What you'll learn |
|------|-----------|-------------------|
| 1 | `step-01-project-setup/` | `Cargo.toml` setup, minimal plugin skeleton |
| 2 | `step-02-minimal-plugin/` | "Hello World" — identity plugin that passes audio through |
| 3 | `step-03-parameters/` | Parameters: `FloatParam` with smoothing for click-free automation |
| 4 | `step-04-dsp/` | DSP: one-pole low-pass filter, `Cutoff` parameter, sample rate handling |
| 5 | `step-05-presets/` | Preset save/load (automatic via `#[derive(Params)]`) |
| 6 | `step-06-transport/` | Host transport: tempo, beat position, playing state |
| 7 | `step-07-gui/` | GUI with `nice-plug-egui`: sliders bound to parameters |
| 8 | `step-08-building/` | Building, `.clap` bundling, and installing for Carla |

## Framework

- **[nice-plug 0.4](https://crates.io/crates/nice-plug)** — the core plugin framework (maintained fork of nih-plug). Provides `nice_export_clap!()` for CLAP export.
- **[nice-plug-egui 0.6](https://crates.io/crates/nice-plug-egui)** — egui GUI adapter (used in steps 7–8).
- **[Carla](https://kx.studio/Applications:Carla)** — recommended CLAP host for testing.

> `nih-plug` as a single umbrella crate is no longer on crates.io (it was split into `nih_plug_core` + related crates). `nice-plug` is the actively maintained fork with CLAP export built in. The API is nearly identical to nih-plug.

## Build

Build all steps at once from the workspace root:

```bash
cargo build --release
```

Build a single step:

```bash
cargo build --release -p step-03-parameters
```

## Install in Carla

Carla scans `~/.clap/` automatically. After building a step:

```bash
PLUGIN_NAME="Tutorial Plugin"
STEP=step-08-building  # or whichever step you want to install

BUNDLE_DIR="$HOME/.clap/${PLUGIN_NAME}.clap"
mkdir -p "${BUNDLE_DIR}/Contents"
cp "${STEP}/target/release/lib${STEP//-/_}.so" "${BUNDLE_DIR}/Contents/${PLUGIN_NAME}.clap"
```

Then:
1. Open Carla
2. Add the plugin from the plugin rack
3. "Tutorial Plugin" appears under the "Tutorial" vendor

The `.clap` file inside `Contents/` must match the bundle directory name (minus the `.clap` extension) for some hosts.

## Testing

- Load the plugin in Carla
- Adjust Gain and Cutoff — Carla automates them from its own panel (no GUI needed for steps 1–6)
- Open the plugin window in steps 7–8 to see the egui GUI with sliders
- Save a Carla project — presets persist across sessions

## Requirements

- Rust 1.87+
- Carla (with CLAP support) for testing
- Internet access for the first `cargo build` (to download dependencies from crates.io)

## License

ISC (same as nice-plug)
