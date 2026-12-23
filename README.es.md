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
4. En la página de configuración, **elegí la carpeta del juego** (la que tiene `game_scarlett_master.exe`). El preset gráfico se elige según la VRAM de tu placa; lo podés cambiar en *Imagen → Preset*.
5. Tocá **Jugar**. La primera vez compila los shaders de tu placa (10 a 30 minutos, no está colgado). Las siguientes veces arranca en segundos.

En el juego: **F9** muestra FPS y memoria, **F10** abre los ajustes gráficos. ¿Actualizás? Descomprimí el zip nuevo en otra carpeta y copiá tu carpeta `data\` vieja (partidas y ajustes).

---

## Qué es

Larp-Donpollo **junta las mejores ideas de varios proyectos de la comunidad** en un solo emulador, adaptadas a mano y probadas en una PC real:

| Proyecto | Qué se tomó |
|---|---|
| [larp-amd](https://github.com/iceboerg00/larp-amd) | Base completa, hasta la **4.7.4**: sin los siete shaders de reemplazo de trazado de rayos (menos cuelgues), audio en hilos propios (sin chasquidos al manejar), íconos de PlayStation, texturas como en la consola |
| [LarpCity / larp](https://github.com/larpcity/larp) | Presión de streaming, liberación de alias y bloques de texturas vacíos, residencia de texturas, límites de RT; y, como los usa VIctory Bogdy, #4620 (una falta de memoria momentánea ya no apaga los heaps para siempre), #4371 (un pedido de disco que falla ya no mata a su hilo) y #5409 (chequeos de relleno en lote) |
| [VODKA](https://github.com/skuza-oss/vodka) | Descompresión libdeflate, informe de lecturas de disco, prioridad de traducción "a demanda" (0.7.3); barreras alrededor de las copias de constantes (contadores de la lluvia) y lecturas de disco atrasadas más rápidas en modo HDD (0.7.4) |
| [vodka-rdna](https://github.com/VGLALALA/vodka-rdna) | Arreglos de VRAM para placas de 8–10 GB: presión al pasarse del presupuesto, slabs más chicos; numeración de hilos wave32 en las ondas de 64 de AMD (#141, de larpcity#2257); copias chicas empaquetadas de a cuatro por bloque en AMD y ahorro de RAM para PCs de 24 GB o menos (#233, del fork de jaxe) |
| MiniXS | Protecciones NaN/bounds en shaders de reemplazo, arreglo del clima, alineación de heaps; cubemaps leídos como arrays de cubos, para que los reflejos usen el cubo correcto (v2.1.2) |
| [VIctory Bogdy](https://github.com/ByBogdy/victory-bogdy) | No está basado en larp, así que no se copió código; sus notas de V2.1–V2.3 señalaron los arreglos de larp de arriba |
| [Port Gellhorn](https://github.com/luannzin/port-gellhorn) | Memoria de streaming en cerca de un tercio del presupuesto de la placa, usada por los presets de VRAM |

### Cambios propios

- **Menos VRAM en placas de menos de 10 GB** (versión nueva). Todo se activa solo según la memoria de la placa; las de 12 GB o más quedan como antes:
  - La presión de streaming ahora sí adelgaza las texturas lejanas (antes se calculaba y no se aplicaba; LarpCity #5691, VODKA 0.7.7). `LARP_BAND_DROP=0` la apaga.
  - Con la placa llena, los heaps vacíos y los tiles sin uso se sueltan en 1 segundo en vez de 30 (vodka-rdna). `LARP_FAST_RELEASE=0` lo apaga.
  - Heaps de 32 MB en vez de 128 (LarpCity #5691) y bloques de copias de 4 MB en vez de 16, para que se vacíen y se liberen antes.
  - El scratch de repuesto queda en 48 MB (antes 128) y las listas en espera sueltan su buffer indirecto si pasa de 1 MB (VODKA 0.7.7).
  - Las estructuras de ray tracing de abajo (BLAS) se arman en modo de memoria mínima (Kelvaroq). `LARP_RT_MIN_MEMORY=0` lo apaga.
  - El traductor de shaders que se espera al enviar sube de prioridad, y el exe se compila con `codegen-units = 1` (VODKA 0.7.7).
  - En la PC de prueba, el pico de VRAM bajó de 8,04 a 7,07 GB contra la 1.2.0, y las copias más el Bind bajaron unos 130 MB más.
  - 1.2.3: bloques de las estructuras de ray tracing y trozos de geometría de 2 MB en vez de 4 en placas de 8 GB o menos, para que uno con una sola pieza adentro retenga menos (con `LARP_RT_SLAB_MB=4` vuelve el tamaño anterior de los bloques). Con la presión de streaming al máximo y la placa pasada de su presupuesto, se sueltan los bloques de scratch ociosos y los heaps vacíos (`LARP_PRESSURE_TRIM=0` lo apaga). `LARP_PRESSURE_EXTRA=1` agrega un nivel más duro que también afina las texturas cercanas; está apagado porque dejaba el juego injugable. El log ahora anota los bytes de las estructuras de ray tracing.
  - 1.2.4: geometría y datos de ray tracing en heaps chicos de 4 MB, trozos de geometría de 256 KB en placas de 8 GB o menos (`LARP_GEOMETRY_CHUNK_KB`; reemplaza a `LARP_GEOMETRY_CHUNK_MB`), y el alias pool (render targets) en tiles compartidos en placas AMD de menos de 10 GB. Después de pasarse del presupuesto, el port sigue devolviendo memoria hasta que haya lugar (`LARP_SPILL_RECOVERY=0` lo apaga), y las copias que nadie leyó en 5 s pasan a la RAM (`LARP_CARD_DEMOTE=0`). Probado solo en una RX 7600.
  - **Para apagar lo nuevo de la 1.2.4**, creá en `bin\` un archivo de texto con solo un `0` adentro: `alias-tiles.txt` para los tiles compartidos (también se apagan solos después de un crash de GPU; borrá `bin\alias-tiles.failed` para volver a probar), `cajas-tiles.txt` para los heaps chicos.
- **El launcher muestra cuánta VRAM usan tus otros programas** (pestaña de diagnóstico), para explicar picos.
- **Los bloques de copias dejan de crecer con la placa llena** (1.2.1): VODKA 0.7.7 los deja crecer, pero el espacio que se libera dentro de un bloque no se vuelve a usar, y jugando quedaban unos 440 MB muertos en una placa de 8 GB. Con el presupuesto justo, las copias chicas van a los bloques empaquetados, que se liberan junto con sus copias.
- **Copias de memoria en la placa limitadas** a una décima parte del presupuesto en placas de menos de 10 GB (`LARP_COPY_CARD_MB`). Arregla el cierre `0x887A0005` cuando la VRAM se pasa del presupuesto.
- **Si la placa se pasa del presupuesto, la presión de streaming sube hasta el máximo** y vuelve a bajar sola cuando hay lugar.
- **Lectura anticipada de disco** por ruta y por bloques (`LARP_READAHEAD`, `LARP_READAHEAD_GB`); apagada en modo HDD.
- **Problema conocido:** abrir el mapa a veces puede trabar el juego en una pantalla azul; guardá antes de abrirlo.
- **Protección de lecturas nulas** en la máquina de scripts (`LARP_SCRIPT_NULL_GUARD`).
- **Larp-Donpollo Launcher:** un launcher propio en inglés y español (*Configuration → Idioma / Language*), en la carpeta [`launcher-donpollo/`](launcher-donpollo/). Desde la 1.2 muestra la intro de Rockstar (antes se salteaba y quedaba la pantalla negra) y activa solo el modo HDD cuando la carpeta del juego está en un disco rígido. Desde la 1.2.1 avisa cuando sale una versión nueva (ese aviso antes nunca se ejecutaba).
- **Presets de VRAM en el launcher: 8, 12 y 16 GB.** En *Automático* (por defecto) el launcher lee la memoria de tu placa antes de jugar y elige el que corresponde. El preset cambia consola (S o X), detalle de texturas, iluminación global, reflejos, modo de FSR y memoria de streaming. El ray tracing y el frame generation quedan prendidos. Las placas de más de 8 GB no quedan atadas a los límites de 8 GB: el tope de copias y la ubicación más ajustada solo se aplican por debajo de 10 GB.
- **También se mira la RAM.** Con 16 GB de RAM (o menos) todos los presets usan Series S, 2000 MB de streaming y menos gente, sin importar la placa, y el launcher te recuerda cerrar el navegador. **16 GB de RAM es el mínimo, 32 GB lo recomendado** (el juego ocupa unos 20 GB en Series S en la PC de prueba). Con 16 GB, dejá el archivo de paginación en un SSD. El camino de 16 GB no está probado en una PC real de 16 GB: se agradecen los reportes.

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

En la 1.2.4, el uso de VRAM más alto registrado en una sesión de unos 30 minutos fue de 6.548 MB, con 6.964 MB disponibles, y manejando por el centro unos 8 minutos se mantuvo en el tope de 30 fps o cerca.

En la 1.2.2, la VRAM promedió entre 6,4 y 6,7 GB según la escena, con un pico de 7,07 GB en una partida de 25 minutos con persecuciones y tiroteos.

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

Créditos a todos los autores de larp, larp-amd, LarpCity, VODKA, vodka-rdna, MiniXS, VIctory Bogdy, Port Gellhorn y jaxe: su trabajo es la base de este proyecto.
