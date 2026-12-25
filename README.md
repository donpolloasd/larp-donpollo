# Larp-Donpollo

**English** · [Español](README.es.md)

**Larp-Donpollo** is an independent, **unofficial** build of [larp-amd](https://github.com/iceboerg00/larp-amd), the compatibility layer that runs Xbox Series titles on Windows. It is tuned and tested mainly for **8 GB AMD Radeon** cards.

> ⚠️ **Unofficial project.** It is not affiliated with or endorsed by Rockstar Games, Take-Two Interactive, Microsoft or any game developer or publisher.
>
> ⚠️ **This repository contains no game files.** It has no game executables, `.rpf` archives, textures, audio or saves. You must supply your own legally obtained files. The only images are the launcher's backgrounds (`launcher-donpollo/fondos/`): official promotional artwork © Rockstar Games, included as wallpapers. It does not ship keys or anything that bypasses protections.

> 💻 **Made for medium-end PCs**: 6-core CPUs and 8 GB graphics cards (e.g. Ryzen 5 + RX 7600 / RTX 3060 class). High-end PCs work too, but every default here is tuned so an 8 GB card does not run out of video memory.

---

## Larp-Donpollo 1.3 is in development

A first look. **There is no download yet and no release date**, and anything here can still change. The download below is still the current release.

![The new launcher](docs/1.3/launcher.jpg)

- **New launcher:** menu at the top, a quick preset on the start screen, every option explained, keyboard, mouse or gamepad, and favourite backgrounds.
- **New F9 panel**, in a full and a short version.
- **New F10 menu** that works with the mouse, and the game pauses while it is open.
- **Isolate keyboard and mouse**, so only the gamepad plays.
- **English and Spanish.**
- **Performance and video memory on 8 GB cards:** work in testing.

*The F9 and F10 images below are designs, not screenshots of the game. Their numbers are placeholders.*

![F10 menu design](docs/1.3/f10-design.png)

<img src="docs/1.3/f9-full-design.png" alt="F9 panel design, full version" width="360">

![F9 panel design, short version](docs/1.3/f9-short-design.png)

---

## Quick start

1. **[⬇ Download the latest release](https://github.com/donpolloasd/larp-donpollo/releases/latest)** (`Larp-Donpollo-x.y.z.zip`).
2. **Unpack** it into a new, empty folder. An SSD is strongly recommended: on a slow hard drive the world loads with missing textures.
3. **Open `Larp-Donpollo.cmd`.**
4. On the settings page, **pick the game's folder** (the one with `game_scarlett_master.exe`). The graphics preset is picked for your card's VRAM; you can change it under *Imagen → Preset*.
5. Press **Play**. The first start builds the shaders for your card once (10–30 minutes, nothing is frozen). Later starts take seconds.

In game: **F9** shows frame rate and memory, **F10** opens the graphics settings. Updating? Unpack the new zip into a new folder and copy your old `data\` folder over (saves and settings).

---

## What it is

Larp-Donpollo **brings together the best ideas from several community projects** into a single emulator. Each idea was ported by hand and tested on a real PC:

| Project | What was taken |
|---|---|
| [larp-amd](https://github.com/iceboerg00/larp-amd) | The whole base, up to **4.7.4**: seven ray-walking replacement shaders removed (fewer RT hangs), audio decoder on its own threads (no crackling while driving), PlayStation prompts, textures sampled as on the console |
| [LarpCity / larp](https://github.com/larpcity/larp) | Streaming pressure, freeing replaced alias layouts and empty texture heaps, texture residency, RT build bounds; and, as VIctory Bogdy uses them, #4620 (a brief out-of-memory no longer turns placed heaps off for good), #4371 (a failing disk request no longer kills its worker) and #5409 (batched fill checks) |
| [VODKA](https://github.com/skuza-oss/vodka) | libdeflate decompression, disk read report, on-demand translator priority (0.7.3); barriers around card constant copies (rain counters) and faster backlogged disk reads in HDD mode (0.7.4) |
| [vodka-rdna](https://github.com/VGLALALA/vodka-rdna) | VRAM fixes for 8–10 GB cards: streaming pressure past the budget, smaller slabs; wave32 lane numbering on 64-lane AMD waves (#141, from larpcity#2257); small copies packed four to a heap on AMD and a RAM saver for PCs with 24 GB or less (#233, from the jaxe fork) |
| MiniXS | NaN and bounds guards in replacement shaders, weather fix, heap alignment; cube maps read as cube arrays, so reflections use the right cube (v2.1.2) |
| [VIctory Bogdy](https://github.com/ByBogdy/victory-bogdy) | Not larp-based, so no code was copied; its V2.1–V2.3 notes pointed to the larp fixes above |
| [Port Gellhorn](https://github.com/luannzin/port-gellhorn) | Streaming memory at about a third of the card's budget, used by the VRAM presets |

### Own changes

- **Less VRAM on cards under 10 GB** (new version). It all turns on by itself from the card's memory; 12 GB cards and up stay as before:
  - Streaming pressure now really thins far textures (it was computed and never applied; LarpCity #5691, VODKA 0.7.7). `LARP_BAND_DROP=0` turns it off.
  - On a full card, empty heaps and idle tiles are let go after 1 second instead of 30 (vodka-rdna). `LARP_FAST_RELEASE=0` turns it off.
  - 32 MB heaps instead of 128 (LarpCity #5691) and 4 MB copy slabs instead of 16, so they empty and go back sooner.
  - Spare scratch capped at 48 MB (was 128), and idle lists drop an indirect buffer past 1 MB (VODKA 0.7.7).
  - Bottom-level ray tracing structures (BLAS) are built with minimum memory (Kelvaroq). `LARP_RT_MIN_MEMORY=0` turns it off.
  - The shader translator a submission waits on gets a priority boost, and the exe is built with `codegen-units = 1` (VODKA 0.7.7).
  - On the test PC, peak VRAM went from 8.04 to 7.07 GB against 1.2.0, and copies plus Bind dropped about 130 MB more.
  - 1.2.3: ray tracing structure slabs and geometry chunks of 2 MB instead of 4 on cards of 8 GB or less, so a slab or chunk with one piece left keeps less (`LARP_RT_SLAB_MB=4` brings the old slab size back). At the top streaming pressure with the card past its budget, idle scratch chunks and empty card heaps are let go (`LARP_PRESSURE_TRIM=0` turns it off). `LARP_PRESSURE_EXTRA=1` adds a harsher level that thins near textures too; it is off, because it made the game unplayable. The log now notes the ray tracing structures' bytes.
  - 1.2.4: geometry and ray tracing data in small 4 MB heaps, geometry chunks of 256 KB on cards of 8 GB or less (`LARP_GEOMETRY_CHUNK_KB`; it replaces `LARP_GEOMETRY_CHUNK_MB`), and the alias pool (render targets) in shared tiles on AMD cards under 10 GB. After going past the budget the layer keeps giving memory back until there is room (`LARP_SPILL_RECOVERY=0` turns it off), and copies nothing has read for 5 s go to the PC's memory (`LARP_CARD_DEMOTE=0`). Tested on an RX 7600 only.
  - **To turn the 1.2.4 changes off**, create a text file in `bin\` with just a `0` in it: `alias-tiles.txt` for the shared tiles (they also turn themselves off after a GPU crash; delete `bin\alias-tiles.failed` to try again), `cajas-tiles.txt` for the small heaps.
- **The launcher shows how much VRAM your other programs use** (diagnostics tab), to explain peaks.
- **Copy slabs stop growing on a full card** (1.2.1): VODKA 0.7.7 lets them grow, but freed ranges in a slab are never reused, and while playing about 440 MB of them sat dead on an 8 GB card. On a tight budget a full card sends small copies to the packed heaps instead, which are freed with their copies.
- **Copies on the card capped** at a tenth of the budget on cards under 10 GB (`LARP_COPY_CARD_MB`). This fixes the `0x887A0005` crash when VRAM went past the budget.
- **Streaming pressure climbs to the top when the card is past its budget** and drops again on its own once there is room.
- **Disk read-ahead** along the last route and by chunks (`LARP_READAHEAD`, `LARP_READAHEAD_GB`); off in HDD mode.
- **Known issue:** opening the map can sometimes freeze the game on a blue screen; save before opening it.
- **Null-read guard** in the script VM (`LARP_SCRIPT_NULL_GUARD`).
- **Larp-Donpollo Launcher:** a launcher of our own, in English and Spanish (*Configuration → Idioma / Language*), in [`launcher-donpollo/`](launcher-donpollo/). Since 1.2 it plays the Rockstar intro (it used to be skipped, leaving a black screen) and turns on HDD mode by itself when the game's folder is on a hard drive. Since 1.2.1 it tells you when a new version is out (that check never ran before).
- **VRAM presets in the launcher: 8, 12 and 16 GB.** On *Automatic* (the default) the launcher reads your card's memory before you play and picks the matching one. A preset sets the console (S or X), texture detail, global illumination, reflections, FSR mode and streaming memory. Ray tracing and frame generation stay on. Cards with more than 8 GB are not held to the 8 GB limits: the copy cap and the tighter placement apply only under 10 GB.
- **System RAM is checked too.** With 16 GB of RAM (or less) every preset uses Series S, 2000 MB of streaming memory and fewer people, whatever the card, and the launcher reminds you to close the browser. **16 GB of RAM is the minimum, 32 GB is recommended** (the game takes about 20 GB on Series S on the test PC). With 16 GB, keep the page file on an SSD. The 16 GB path is untested on a real 16 GB PC: reports are welcome.

---

## Test PC and real results

| Component | |
|---|---|
| CPU | AMD Ryzen 5 5600G (6 cores / 12 threads) |
| GPU | AMD Radeon RX 7600, 8 GB |
| RAM | 32 GB |
| OS | Windows 11 Pro |
| Emulated console | Xbox Series S |

**FPS measured in game** (from `logs\play.log`, a session of about 20 minutes, counting only time in the open world):

| | FPS |
|---|---|
| Game frames, median | **30** |
| Lowest 10% | 28 |
| Worst moment | 22 |
| **Shown on screen with Frame Generation 2x** | **~60** |

In 1.2.4, the highest VRAM use logged in a session of about 30 minutes was 6,548 MB, with 6,964 MB available, and driving through downtown for about 8 minutes stayed at or near the 30 fps cap.

In 1.2.2, VRAM averaged 6.4 to 6.7 GB depending on the scene, with a 7.07 GB peak over a 25-minute session of chases and shootouts.

### Settings used

**Game** (`settings.ini` or the F10 menu):

| Setting | Value |
|---|---|
| Resolution | 1920×1080, borderless |
| Frame rate cap | 30 (`frame_rate=30`) |
| Upscaler | FSR, Performance mode, no extra sharpening |
| Frame generation | FSR, 2x |
| Anti-Lag 2 | On |
| Reflex | Off |
| Global illumination | Low |
| Reflections | Low |
| Game TAA | Off (FSR replaces it) |

**larp** (`options.ini`):

| Option | Value |
|---|---|
| Console | Xbox Series S |
| `crowd_density` / `traffic_density` | 0.7 |
| `stream_budget` | 3000 |
| `weather_fix` | on |
| `shader_replace` | on |
| `cpu_cores` | fast |
| `compile_threads` | max |
| `fsr_fg_version` | 3.1 |

---

## Building

Build it the same way as larp-amd:

```powershell
cargo build --release -p larp
```

You need the toolchain from `rust-toolchain.toml` and `dxc.exe` from the Vulkan SDK. The executable is written to `target\release\larp.exe`. Put it in the `bin\` folder of a larp-amd 4.7.x install.

The original larp-amd README is in [`docs/README-larp-amd.md`](docs/README-larp-amd.md).

---

## License

- The larp code (everything except `launcher-donpollo/`) is **GPL-3.0-or-later**, like the original larp-amd. See [`LICENSE`](LICENSE).
- The launcher in `launcher-donpollo/` is **MIT**, except `bin/launch.ps1`, which comes from larp-amd and stays GPL-3.0. See [`launcher-donpollo/LICENSE`](launcher-donpollo/LICENSE).

Credit goes to all the authors of larp, larp-amd, LarpCity, VODKA, vodka-rdna, MiniXS, VIctory Bogdy, Port Gellhorn and jaxe: their work is the base of this project.
