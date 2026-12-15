# Larp-Donpollo

**Español** · [English](README.md)

**Larp-Donpollo** es una versión propia y **no oficial** de [larp-amd](https://github.com/iceboerg00/larp-amd), la capa de compatibilidad que corre títulos de Xbox Series en Windows. Está armada y probada sobre todo para placas **AMD Radeon de 8 GB**.

> ⚠️ **Proyecto no oficial.** No está afiliado a Rockstar Games, Take-Two Interactive, Microsoft ni a ningún desarrollador o distribuidor, y nadie de ellos lo respalda.
>
> ⚠️ **Este repositorio no contiene archivos del juego.** No hay ejecutables del juego, archivos `.rpf`, texturas, audio ni partidas guardadas. Tenés que usar tus propios archivos, obtenidos de forma legal. Las únicas imágenes son los fondos del launcher (`launcher-donpollo/fondos/`): arte promocional oficial © Rockstar Games, incluido como fondos de pantalla. Tampoco se distribuyen claves ni nada que sirva para saltear protecciones.

> 💻 **Hecho para PCs de gama media**: procesadores de 6 núcleos y placas de video de 8 GB (por ejemplo Ryzen 5 + RX 7600 / RTX 3060). En PCs de gama alta también anda, pero todo viene ajustado para que una placa de 8 GB no se quede sin memoria de video.

---

## Inicio rápido

1. **[⬇ Bajá la última versión](https://github.com/donpolloasd/larp-donpollo/releases/latest)** (`Larp-Donpollo-x.y.z.zip`).
2. **Descomprimila** en una carpeta nueva y vacía. Mejor en un SSD: en un disco rígido lento el mundo carga con texturas faltantes.
3. **Abrí `Larp-Donpollo.cmd`.**
4. En la página de configuración, **elegí la carpeta del juego** (la que tiene `game_scarlett_master.exe`).
5. Tocá **Jugar**. La primera vez compila los shaders de tu placa (10 a 30 minutos, no está colgado). Las siguientes veces arranca en segundos.

En el juego: **F9** muestra FPS y memoria, **F10** abre los ajustes gráficos. ¿Actualizás? Descomprimí el zip nuevo en otra carpeta y copiá tu carpeta `data\` vieja (partidas y ajustes).

---

## Qué es

Larp-Donpollo **junta las mejores ideas de varios proyectos de la comunidad** en un solo emulador, adaptadas a mano y probadas en una PC real:

| Proyecto | Qué se tomó |
|---|---|
| [larp-amd](https://github.com/iceboerg00/larp-amd) | Base completa (4.7.2 + los arreglos de la 4.7.3) |
| [LarpCity / larp](https://github.com/larpcity/larp) | Presión de streaming, liberación de alias y bloques de texturas vacíos, residencia de texturas, límites de RT |
| [VODKA](https://github.com/skuza-oss/vodka) | Descompresión libdeflate, informe de lecturas de disco, prioridad de traducción "a demanda" (0.7.3) |
| [vodka-rdna](https://github.com/VGLALALA/vodka-rdna) | Arreglos de VRAM para placas de 8–10 GB: presión al pasarse del presupuesto, slabs más chicos |
| MiniXS | Protecciones NaN/bounds en shaders de reemplazo, arreglo del clima, alineación de heaps |

### Cambios propios

- **Copias de memoria en la placa limitadas** a una décima parte del presupuesto en placas de menos de 10 GB (`LARP_COPY_CARD_MB`). Arregla el cierre `0x887A0005` cuando la VRAM se pasa del presupuesto.
- **Si la placa se pasa del presupuesto, la presión de streaming sube hasta el máximo** y vuelve a bajar sola cuando hay lugar.
- **Lectura anticipada de disco** por ruta y por bloques (`LARP_READAHEAD`, `LARP_READAHEAD_GB`).
- **Protección de lecturas nulas** en la máquina de scripts (`LARP_SCRIPT_NULL_GUARD`).
- **Larp-Donpollo Launcher:** un launcher propio en español, en la carpeta [`launcher-donpollo/`](launcher-donpollo/).

---

## PC de prueba y resultados reales

| Componente | |
|---|---|
| Procesador | AMD Ryzen 5 5600G (6 núcleos / 12 hilos) |
| Placa de video | AMD Radeon RX 7600, 8 GB |
| RAM | 32 GB |
| Sistema | Windows 11 Pro |
| Consola emulada | Xbox Series S |

**FPS medidos en juego** (registro `logs\play.log`, sesión de unos 20 minutos, solo con el mundo en pantalla):

| | FPS |
|---|---|
| Cuadros del juego (mediana) | **30** |
| 10% más bajo | 28 |
| Peor momento | 22 |
| **En pantalla con Frame Generation 2x** | **~60** |

La VRAM se mantuvo entre 6,5 y 6,8 GB, con picos de 7,6 GB que larp liberó solo sin cerrarse.

### Ajustes usados

**Juego** (`settings.ini` o el menú F10):

| Ajuste | Valor |
|---|---|
| Resolución | 1920×1080, sin bordes |
| Límite de cuadros | 30 (`frame_rate=30`) |
| Escalado | FSR, modo Rendimiento, sin nitidez extra |
| Generación de cuadros | FSR, 2x |
| Anti-Lag 2 | Activado |
| Reflex | Apagado |
| Iluminación global | Baja |
| Reflejos | Bajos |
| TAA del juego | Apagado (lo reemplaza FSR) |

**larp** (`options.ini`):

| Opción | Valor |
|---|---|
| Consola | Xbox Series S |
| `crowd_density` / `traffic_density` | 0.7 |
| `stream_budget` | 3000 |
| `weather_fix` | on |
| `shader_replace` | on |
| `cpu_cores` | fast |
| `compile_threads` | max |
| `fsr_fg_version` | 3.1 |

---

## Compilar

Se compila igual que larp-amd:

```powershell
cargo build --release -p larp
```

Requiere el toolchain de `rust-toolchain.toml` y `dxc.exe` del Vulkan SDK. El ejecutable queda en `target\release\larp.exe`. Ponelo en la carpeta `bin\` de una instalación de larp-amd 4.7.x.

El README original de larp-amd está en [`docs/README-larp-amd.md`](docs/README-larp-amd.md).

---

## Licencia

- El código de larp (todo menos `launcher-donpollo/`) es **GPL-3.0-or-later**, como el larp-amd original. Ver [`LICENSE`](LICENSE).
- El launcher en `launcher-donpollo/` es **MIT**, salvo `bin/launch.ps1`, que viene de larp-amd y sigue siendo GPL-3.0. Ver [`launcher-donpollo/LICENSE`](launcher-donpollo/LICENSE).

Créditos a todos los autores de larp, larp-amd, LarpCity, VODKA, vodka-rdna y MiniXS: su trabajo es la base de este proyecto.
