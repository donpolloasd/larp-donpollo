# Larp-Donpollo

**English** · [Español](README.es.md)

**Larp-Donpollo** is an independent, **unofficial** build of [larp-amd](https://github.com/iceboerg00/larp-amd), the compatibility layer that runs Xbox Series titles on Windows. It is tuned and tested mainly for **8 GB AMD Radeon** cards.

> ⚠️ **Unofficial project.** It is not affiliated with or endorsed by Rockstar Games, Take-Two Interactive, Microsoft or any game developer or publisher.
>
> ⚠️ **This repository contains no game files.** It has no executables, `.rpf` archives, textures, audio, saves or official artwork. You must supply your own legally obtained files. It does not ship keys or anything that bypasses protections.

---

## What it is

Larp-Donpollo **brings together the best ideas from several community projects** into a single emulator. Each idea was ported by hand and tested on a real PC:

| Project | What was taken |
|---|---|
| [larp-amd](https://github.com/iceboerg00/larp-amd) | The whole base (4.7.2 plus the 4.7.3 fixes) |
| [LarpCity / larp](https://github.com/larpcity/larp) | Streaming pressure, freeing replaced alias layouts and empty texture heaps, texture residency, RT build bounds |
| [VODKA](https://github.com/skuza-oss/vodka) | libdeflate decompression, disk read report, on-demand translator priority (0.7.3) |
| [vodka-rdna](https://github.com/VGLALALA/vodka-rdna) | VRAM fixes for 8–10 GB cards: streaming pressure past the budget, smaller slabs |
| MiniXS | NaN and bounds guards in replacement shaders, weather fix, heap alignment |

### Own changes

- **Copies on the card capped** at a tenth of the budget on cards under 10 GB (`LARP_COPY_CARD_MB`). This fixes the `0x887A0005` crash when VRAM went past the budget.
- **Streaming pressure climbs to the top when the card is past its budget** and drops again on its own once there is room.
- **Disk read-ahead** along the last route and by chunks (`LARP_READAHEAD`, `LARP_READAHEAD_GB`).
- **Null-read guard** in the script VM (`LARP_SCRIPT_NULL_GUARD`).
- **Larp-Donpollo Launcher:** a launcher of our own, in Spanish, in [`launcher-donpollo/`](launcher-donpollo/).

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

VRAM stayed between 6.5 and 6.8 GB. Peaks of 7.6 GB were freed by larp on its own, with no crash.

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

Credit goes to all the authors of larp, larp-amd, LarpCity, VODKA, vodka-rdna and MiniXS: their work is the base of this project.
