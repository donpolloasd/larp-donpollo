# Larp-Donpollo Launcher: launcher de Larp-Donpollo (WPF en PowerShell).
# Todo ajuste se guarda al tocarlo: options.ini, data\7952987A\settings.ini, game-dir.txt y launcher.ini (s o x).
# Fondos: cualquier .jpg/.png en la carpeta fondos\.
Add-Type -AssemblyName PresentationFramework, PresentationCore, WindowsBase, System.Xaml, System.Windows.Forms

$Root = Split-Path -Parent $PSScriptRoot
$OptIni = Join-Path $Root 'options.ini'
$SetIni = Join-Path $Root 'data\7952987A\settings.ini'
$GameDirFile = Join-Path $Root 'game-dir.txt'
$ConsoleFile = Join-Path $Root 'launcher.ini'
$Fondos = Join-Path $Root 'fondos'
$Launch = Join-Path $PSScriptRoot 'launch.ps1'
New-Item -ItemType Directory -Force $Fondos | Out-Null
$Inv = [Globalization.CultureInfo]::InvariantCulture
$Motion = [Windows.SystemParameters]::ClientAreaAnimation

# ---- Idioma: inglés por defecto; idioma.txt con "es" pasa a español (Configuración -> Idioma). ----
$IdiomaFile = Join-Path $Root 'idioma.txt'
$Idioma = if ((Test-Path $IdiomaFile) -and ((Get-Content $IdiomaFile -Raw).Trim() -eq 'es')) { 'es' } else { 'en' }
$TrEn = New-Object 'System.Collections.Generic.Dictionary[string,string]'
foreach ($p in ([ordered]@{
    'Jugar' = 'Play'
    'Ajustes' = 'Settings'
    'Imagen' = 'Picture'
    'Mundo' = 'World'
    'Rendimiento' = 'Performance'
    'Avanzado' = 'Advanced'
    'Opciones de larp' = 'larp options'
    'Ajustes del juego' = 'Game settings'
    'Configuración' = 'Configuration'
    'Minimizar' = 'Minimize'
    'Cerrar' = 'Close'
    '  ·  Guardado' = '  ·  Saved'
    'No pude consultar {0} en GitHub.' = 'Could not reach {0} on GitHub.'
    'La versión {0} no trae un archivo para PC.' = 'Version {0} has no file for PC.'
    'Instalar {1} {2}\n\nArchivo: {3}\nTamaño: {0:N1} MB\nDe: github.com/{4}\n\nLos mods de terceros corren dentro del juego. Instalalos solo si confiás en el autor.' = 'Install {1} {2}\n\nFile: {3}\nSize: {0:N1} MB\nFrom: github.com/{4}\n\nThird-party mods run inside the game. Install them only if you trust the author.'
    'Instalado' = 'Installed'
    'Falló' = 'Failed'
    'No se pudo instalar {0}.' = 'Could not install {0}.'
    'No hay registro de una partida.' = 'No game session recorded.'
    'Sin datos.' = 'No data.'
    'La placa de video se colgó (device removed). Casi siempre es memoria de video llena: bajá el presupuesto de streaming o las texturas.' = 'The graphics card hung (device removed). It is almost always full video memory: lower the streaming budget or the textures.'
    'La placa dejó de responder (GPU hang). Puede ser el driver o el ray tracing.' = 'The graphics card stopped responding (GPU hang). It can be the driver or ray tracing.'
    'Acceso inválido a memoria. Si pasa al compilar shaders, es el compilador de AMD.' = 'Invalid memory access. If it happens while compiling shaders, it is the AMD compiler.'
    'El juego abortó al reservar memoria (suele ser el agua).' = 'The game aborted while reserving memory (usually the water).'
    'Falta memoria o un archivo está incompleto (por ejemplo ttdb_graphics.ttpf).' = 'Out of memory, or a file is incomplete (for example ttdb_graphics.ttpf).'
    'Cerró sin error registrado.' = 'Closed with no error recorded.'
    'Pico de {0} MB sobre {1} MB disponibles' = 'Peak of {0} MB out of {1} MB available'
    '. Se pasó del límite: ahí suele crashear.' = '. It went over the limit: that is where it usually crashes.'
    '. Quedó dentro del límite.' = '. It stayed within the limit.'
    '{0} lecturas tardaron más de 50 ms. Muchas indican un disco lento: texturas que parpadean.' = '{0} reads took over 50 ms. Many of them mean a slow disk: textures that flicker.'
    'Cómo se ve y cuántos cuadros apunta el juego. Se guarda al tocar.' = 'How the game looks and which frame rate it aims for. Saved as you change it.'
    'Preset según tu placa' = 'Preset for your graphics card'
    'Preset' = 'Preset'
    'Tu placa tiene {0} GB de memoria de video: el automático usa el de {1} GB. Cambia consola, calidad, escalado y memoria de texturas.' = 'Your card has {0} GB of video memory: Automatic uses the {1} GB one. It sets the console, quality, upscaling and texture memory.'
    ' Tenés {0} GB de RAM: se usa Series S y menos streaming; cerrá el navegador y otros programas antes de jugar.' = ' You have {0} GB of RAM: Series S and less streaming are used; close the browser and other programs before playing.'
    'Automático ({0} GB)' = 'Automatic ({0} GB)'
    'Fluidez' = 'Smoothness'
    'Cuadros por segundo' = 'Frames per second'
    'Con 30 fijos y el frame generation se ven 60 parejos.' = 'At a fixed 30 with frame generation you see a steady 60.'
    'Del juego' = 'Game default'
    'Frame generation' = 'Frame generation'
    'Inventa un cuadro entre cada par: el doble de fluidez.' = 'Makes up a frame between each pair: twice as smooth.'
    'Apagado' = 'Off'
    'Generador de cuadros' = 'Frame generator'
    'Qué tecnología inventa los cuadros intermedios.' = 'Which technology makes the in-between frames.'
    'Escalado' = 'Upscaling'
    'Escalador' = 'Upscaler'
    'Dibuja más chico y agranda: más fps con poca pérdida.' = 'Renders smaller and scales up: more fps with little loss.'
    'Calidad del escalador' = 'Upscaler quality'
    'Menos calidad, menos trabajo para la placa de video.' = 'Less quality, less work for the graphics card.'
    'Nativa' = 'Native'
    'Calidad' = 'Quality'
    'Equilibrado' = 'Balanced'
    'Ultra rendimiento' = 'Ultra performance'
    'Resolución' = 'Resolution'
    'La de salida. Tu monitor es 1920×1080.' = 'The output resolution. Your monitor is 1920×1080.'
    'Ventana sin bordes' = 'Borderless window'
    'Pantalla completa sin cambiar el modo del monitor.' = 'Full screen without changing the monitor mode.'
    'Sí' = 'Yes'
    'Detalle' = 'Detail'
    'Iluminación global' = 'Global illumination'
    'En baja parpadean manchas oscuras de luz.' = 'On low, dark light patches flicker.'
    'Baja' = 'Low'
    'Media' = 'Medium'
    'Alta' = 'High'
    'Texturas' = 'Textures'
    'Completas se ven como en la consola pero usan más memoria de video.' = 'Full looks like the console but uses more video memory.'
    'Completas' = 'Full'
    '1 nivel menos' = '1 level down'
    '2 niveles menos' = '2 levels down'
    'Todos los ajustes del juego' = 'All game settings'
    'Sombras, reflejos, agua, pasto y 90 más en Ajustes del juego.' = 'Shadows, reflections, water, grass and 90 more in Game settings.'
    'Ver' = 'View'
    'Gente, tráfico y clima del mundo. Se aplica al arrancar.' = 'People, traffic and weather in the world. Applied at start.'
    'Como el juego' = 'As the game'
    'Calles' = 'Streets'
    'Gente en la calle' = 'People on the street'
    'Menos gente, menos trabajo para el procesador en la ciudad.' = 'Fewer people, less work for the CPU in the city.'
    'Tráfico' = 'Traffic'
    'Autos circulando y estacionados.' = 'Moving and parked cars.'
    'Cielo' = 'Sky'
    'Clima como en la consola' = 'Weather as on the console'
    'Arreglo de MiniXS: clima dinámico y estaciones que avanzan.' = 'MiniXS fix: dynamic weather and seasons that move on.'
    'Activado' = 'On'
    'Controles' = 'Controls'
    'Botones que muestra el juego' = 'Button prompts shown by the game'
    'Teclado' = 'Keyboard'
    'Mouse como en Darner' = 'Mouse as in Darner'
    'El mouse mueve la cámara 1:1, sin simular un stick.' = 'The mouse moves the camera 1:1, without simulating a stick.'
    'Memoria de video, procesador y disco. Se aplica al arrancar.' = 'Video memory, CPU and disk. Applied at start.'
    'Memoria de video' = 'Video memory'
    'Reserva de texturas chica' = 'Small texture pool'
    'Evita que la memoria de video se desborde después de dormir.' = 'Keeps video memory from overflowing after sleeping.'
    'Activada' = 'On'
    'Apagada' = 'Off'
    'Presupuesto de streaming' = 'Streaming budget'
    'MB para texturas del mundo. El del juego en Series S es 3977.' = 'MB for world textures. The game uses 3977 on Series S.'
    'Procesador' = 'CPU'
    'Hilos de dibujo' = 'Recording threads'
    'Menos hilos pelean menos por el procesador en los tiroteos.' = 'Fewer threads fight less over the CPU in shootouts.'
    'Hilos que descomprimen' = 'Decompression threads'
    'Menos deja más procesador al juego mientras carga.' = 'Fewer leaves more CPU to the game while it loads.'
    'Todos' = 'All'
    'Ritmo parejo de cuadros' = 'Even frame pacing'
    'Menos tirones, a veces 1 o 2 fps menos de promedio.' = 'Fewer stutters, sometimes 1 or 2 fps lower on average.'
    'Encendido' = 'On'
    'Núcleos del procesador' = 'CPU cores'
    'Rápidos: los mejores núcleos. Libre: decide Windows.' = 'Fast: the best cores. Free: Windows decides.'
    'Rápidos' = 'Fast'
    'Libre' = 'Free'
    'Como la consola' = 'As the console'
    'Disco' = 'Disk'
    'Lecturas a la vez' = 'Reads at once'
    'En un disco mecánico, 2 evita que el cabezal salte.' = 'On a hard drive, 2 keeps the head from jumping around.'
    'Sin límite' = 'No limit'
    'Latencia' = 'Latency'
    'En el juego: lo decidís con F10.' = 'In game: you choose it with F10.'
    'En el juego' = 'In game'
    'Todas las líneas de options.ini, con su explicación original. Se aplica al arrancar.' = 'Every line of options.ini, with its original explanation. Applied at start.'
    'Los {0} ajustes que larp le pasa al juego. Del juego deja el valor de la consola.' = 'The {0} settings larp passes to the game. Game default keeps the console value.'
    'Probados' = 'Tested'
    'Sin probar: algunos pueden no hacer nada' = 'Untested: some may do nothing'
    'larp carga cada .asi y .dll de la carpeta mods al arrancar. Se aplica al arrancar.' = 'larp loads every .asi and .dll in the mods folder at start. Applied at start.'
    'Instalados' = 'Installed'
    'Todavía no hay mods' = 'No mods yet'
    'Bajá uno de la lista de abajo y tocá Instalar desde archivo.' = 'Download one from the list below and press Install from file.'
    'Instalar desde archivo…' = 'Install from file…'
    'Agregar un mod' = 'Add a mod'
    'Acepta .asi, .dll o un .zip. Revisá que venga del repositorio del autor.' = 'Takes .asi, .dll or a .zip. Check that it comes from the author''s repository.'
    'Carpeta de mods' = 'Mods folder'
    'Abrir' = 'Open'
    'Apagar todos los mods' = 'Turn off all mods'
    'Arranca larp sin cargar ninguno (LARP_NO_MODS=1).' = 'Starts larp without loading any (LARP_NO_MODS=1).'
    'Cargarlos' = 'Load them'
    'No cargar' = 'Don''t load'
    'Probados en larp-amd (PortWatch)' = 'Tested on larp-amd (PortWatch)'
    'Extensor de scripts .asi y Luau con menú de trainer. Base de muchos mods.' = '.asi and Luau script extender with a trainer menu. The base of many mods.'
    'Menú y trainer del modo historia, sobre ViceHook.' = 'Story mode menu and trainer, on ViceHook.'
    'Trainer con overlay y coop P2P. Pesa unos 86 MB.' = 'Trainer with overlay and P2P co-op. About 86 MB.'
    'Menú del modo historia con ajustes de fps y 120 Hz.' = 'Story mode menu with fps and 120 Hz settings.'
    'Cargador de paquetes de mods con recarga en caliente.' = 'Mod pack loader with hot reload.'
    'Cambio de protagonista' = 'Protagonist swap'
    'Reemplaza a Lucia o Jason por otro personaje, menú con F5.' = 'Replaces Lucia or Jason with another character, menu on F5.'
    'Deezer como estación en la rueda de radios.' = 'Deezer as a station on the radio wheel.'
    'Logros en pantalla, con soporte de joystick.' = 'On-screen achievements, with gamepad support.'
    'Cambia a Lucia por Mandy en todo el juego. No publica versiones: se baja a mano.' = 'Swaps Lucia for Mandy in the whole game. No releases: download it by hand.'
    'Multijugador con servidor propio. Es un programa aparte.' = 'Multiplayer with its own server. A separate program.'
    'Pasa partidas entre consolas y emuladores. Programa aparte.' = 'Moves saves between consoles and emulators. A separate program.'
    'Instalar' = 'Install'
    'Ver página' = 'View page'
    'Hechos por nosotros' = 'Made by us'
    'Hacer copia' = 'Make a copy'
    'Copia guardada en ' = 'Copy saved in '
    'No se pudo hacer la copia: ' = 'The copy could not be made: '
    'Ver copias' = 'View copies'
    'Copia de partidas' = 'Save backup'
    'Idea de Save to Anything: guarda tus partidas antes de probar un mod. Para volver, copiá una copia sobre saves.' = 'Idea from Save to Anything: back up your saves before trying a mod. To go back, copy a backup over saves.'
    'Último cierre del juego' = 'Last time the game closed'
    'Memoria de video en la última partida' = 'Video memory in the last session'
    'Disco en la última partida' = 'Disk in the last session'
    'Memoria de video de otros programas' = 'Video memory used by other programs'
    'Ahora: {0} MB en otros programas' = 'Now: {0} MB in other programs'
    '. Cerrá los que no uses antes de jugar: es margen que le falta al juego.' = '. Close the ones you do not need before playing: that is headroom the game is missing.'
    'Windows no dio el dato.' = 'Windows did not report it.'
    'Dónde está el juego y cómo arranca.' = 'Where the game is and how it starts.'
    'Juego' = 'Game'
    'Elegir…' = 'Choose…'
    'Encontré el juego en esa carpeta.' = 'Found the game in that folder.'
    'No encuentro game_scarlett_master.exe en esa carpeta.' = 'Can''t find game_scarlett_master.exe in that folder.'
    'Guardado. Encontré el juego en esa carpeta.' = 'Saved. Found the game in that folder.'
    'No encuentro game_scarlett_master.exe ahí. Elegí la carpeta del juego.' = 'Can''t find game_scarlett_master.exe there. Pick the game''s folder.'
    'Carpeta del juego (la que tiene game_scarlett_master.exe)' = 'Game folder (the one with game_scarlett_master.exe)'
    'Carpeta del juego' = 'Game folder'
    'El volcado de Xbox de GTA VI.' = 'The Xbox dump of GTA VI.'
    'Consola' = 'Console'
    'Series S pide menos a la PC; Series X tiene más detalle y memoria.' = 'Series S asks less of the PC; Series X has more detail and memory.'
    'Carpetas' = 'Folders'
    'Fondos del launcher' = 'Launcher backgrounds'
    'Poné fotos .jpg o .png acá y se alternan en el inicio.' = 'Put .jpg or .png pictures here and they rotate on the home page.'
    'Registros' = 'Logs'
    'play.log y play.prev.log de cada partida.' = 'play.log and play.prev.log of each session.'
    'Datos del juego' = 'Game data'
    'Partidas guardadas y settings.ini.' = 'Saves and settings.ini.'
    'Importar…' = 'Import…'
    'Carpeta de otra instalación de Larp-Donpollo (la que tiene Larp-Donpollo.cmd)' = 'Folder of another Larp-Donpollo install (the one with Larp-Donpollo.cmd)'
    'Esa es esta misma carpeta.' = 'That is this same folder.'
    'No encuentro cache\shaders ni cache\pipelines ahí. Elegí la carpeta de otra instalación de Larp-Donpollo.' = 'Can''t find cache\shaders or cache\pipelines there. Pick the folder of another Larp-Donpollo install.'
    'desconocida' = 'unknown'
    'Esa carpeta es de otra versión de larp:\n\n  Esa: {0}\n  Esta: {1}\n\nSi la traducción de shaders cambió entre versiones, casi nada del caché va a servir y larp lo vuelve a armar igual. No rompe nada: larp revisa cada shader antes de usarlo.\n\n¿Copiar igual?' = 'That folder is from another larp version:\n\n  That one: {0}\n  This one: {1}\n\nIf the shader translation changed between versions, almost none of the cache will help and larp builds it again anyway. Nothing breaks: larp checks every shader before using it.\n\nCopy anyway?'
    'Importar caché' = 'Import cache'
    'No se copió nada.' = 'Nothing was copied.'
    'Copiando el caché… puede tardar unos minutos.' = 'Copying the cache… it can take a few minutes.'
    'Algo no se pudo copiar (¿disco lleno o archivos en uso?). Lo que se copió sirve igual.' = 'Something could not be copied (disk full or files in use?). What was copied still helps.'
    'Listo. El próximo arranque usa lo que sirva de ese caché.' = 'Done. The next start uses whatever helps from that cache.'
    'Caché' = 'Cache'
    'Importar caché de otra versión' = 'Import cache from another version'
    'Copia los shaders y pipelines ya armados de otra carpeta de Larp-Donpollo, para no esperar la primera carga. Sirve sobre todo entre versiones que no cambian la traducción de shaders.' = 'Copies the shaders and pipelines already built in another Larp-Donpollo folder, so you don''t wait for the first load. Helps most between versions that don''t change the shader translation.'
    'Acerca de' = 'About'
    'Versión de larp' = 'larp version'
    'Idioma' = 'Language'
    'Idioma del juego' = 'Game language'
    'Texto y subtítulos del juego. Auto usa el idioma de Windows. Se aplica al arrancar.' = 'The game''s text and subtitles. Auto uses the Windows language. Applies at start.'
    'Español (Latinoamérica)' = 'Spanish (Latin America)'
    'Español (España)' = 'Spanish (Spain)'
    'Idioma del launcher. Se reabre para aplicarlo.' = 'Launcher language. It reopens to apply it.'
    'fps del juego' = 'game fps'
    ' con frame generation 2x' = ' with frame generation 2x'
    'Todavía no hay partidas registradas.' = 'No sessions recorded yet.'
    'La última partida terminó con un crash  ·  ' = 'The last session ended in a crash  ·  '
    'Última partida: {0:0.#} fps de mediana, {1:0.#} en los peores momentos  ·  {2} min  ·  {3}' = 'Last session: {0:0.#} fps median, {1:0.#} at the worst moments  ·  {2} min  ·  {3}'
    'Última partida: ' = 'Last session: '
    'Falta elegir la carpeta del juego para poder jugar.' = 'Pick the game''s folder to be able to play.'
    'Arrancando…' = 'Starting…'
    'Salió Larp-Donpollo {0} (tenés {1}).\n\n¿Querés abrir la página para bajarla?\n\nSi decís que no, no te vuelvo a avisar de esta versión.' = 'Larp-Donpollo {0} is out (you have {1}).\n\nOpen the page to download it?\n\nIf you say no, you won''t be told about this version again.'
    'Versión nueva' = 'New version'
}).GetEnumerator()) { $TrEn[$p.Key] = $p.Value }
function T([string]$s) {
    $r = $s
    if ($Idioma -ne 'es' -and $TrEn.ContainsKey($s)) { $r = $TrEn[$s] }
    $r.Replace('\n', "`n")
}
# Textos fijos de la ventana (XAML): se traducen una vez después de cargarla.
function Convert-Tree($el) {
    if ($el -is [Windows.Controls.TextBlock] -and $el.Text -and $el.Inlines.Count -le 1) { $el.Text = T $el.Text.Trim() }
    if ($el -is [Windows.Controls.ContentControl] -and $el.Content -is [string]) { $el.Content = T $el.Content.Trim() }
    $n = [Windows.Automation.AutomationProperties]::GetName($el)
    if ($n) { [Windows.Automation.AutomationProperties]::SetName($el, (T $n)) }
    foreach ($c in [Windows.LogicalTreeHelper]::GetChildren($el)) { if ($c -is [Windows.DependencyObject]) { Convert-Tree $c } }
}

function Read-Text([string]$p) {
    $b = [IO.File]::ReadAllBytes($p)
    $bom = $b.Length -ge 3 -and $b[0] -eq 0xEF -and $b[1] -eq 0xBB -and $b[2] -eq 0xBF
    $o = if ($bom) { 3 } else { 0 }
    @{ Text = [Text.Encoding]::UTF8.GetString($b, $o, $b.Length - $o); Bom = $bom }
}
function Write-Text([string]$p, $t) {
    $out = [Text.Encoding]::UTF8.GetBytes($t.Text)
    if ($t.Bom) { $out = [byte[]](0xEF, 0xBB, 0xBF) + $out }
    [IO.File]::WriteAllBytes($p, $out)
}
function Get-IniValue([string]$path, [string]$key, [string]$def = $null) {
    if (-not (Test-Path $path)) { return $def }
    foreach ($l in [IO.File]::ReadAllLines($path)) {
        if ($l -match "^\s*$([regex]::Escape($key))\s*=\s*(.*?)\s*$") { return $Matches[1] }
    }
    $def
}
function Set-IniValue([string]$path, [string]$key, $value, [string]$section = $null) {
    if (-not (Test-Path -LiteralPath $path)) {
        # Todavía no existe (settings.ini antes de la primera partida): sin esto el ajuste se perdía.
        if ($null -eq $value) { return }
        New-Item -ItemType Directory -Force (Split-Path -Parent $path) | Out-Null
        $cab = if ($section) { "[$section]`r`n" } else { '' }
        Write-Text $path @{ Text = "$cab$key = $value`r`n"; Bom = $false }
        return
    }
    $t = Read-Text $path
    $nl = if ($t.Text.Contains("`r`n")) { "`r`n" } else { "`n" }
    $k = [regex]::Escape($key)
    $rx = [regex]"(?m)^\s*$k\s*=[^\r\n]*(\r?\n)?"
    if ($null -eq $value) { $t.Text = $rx.Replace($t.Text, '', 1) }
    elseif ($rx.IsMatch($t.Text)) { $t.Text = ([regex]"(?m)^([ \t]*$k[ \t]*=[ \t]*)[^\r\n]*").Replace($t.Text, ('${1}' + "$value".Replace('$', '$$')), 1) }
    elseif ($section -and $t.Text -match "(?m)^\[$([regex]::Escape($section))\][^\r\n]*\r?\n") {
        $i = $t.Text.IndexOf($Matches[0]) + $Matches[0].Length
        $t.Text = $t.Text.Insert($i, "$key = $value$nl")
    } else { $t.Text = $t.Text.TrimEnd("`r", "`n") + $nl + "$key = $value" + $nl }
    Write-Text $path $t
}

function Get-LarpOptions {
    $choices = @{}
    if (Test-Path $Launch) {
        foreach ($m in [regex]::Matches([IO.File]::ReadAllText($Launch), "\`$opt\['([a-z_0-9]+)'\] -notin ((?:'[^']*'(?:, )?)+)")) {
            $choices[$m.Groups[1].Value] = @([regex]::Matches($m.Groups[2].Value, "'([^']*)'") | ForEach-Object { $_.Groups[1].Value })
        }
    }
    $list = New-Object System.Collections.Generic.List[object]
    $help = New-Object System.Collections.Generic.List[string]
    foreach ($l in [IO.File]::ReadAllLines($OptIni)) {
        $l = $l.TrimStart([char]0xFEFF)
        if ($l -match '^\s*;\s?(.*)$') { $help.Add($Matches[1]) }
        elseif ($l -match '^\s*([a-z_0-9]+)\s*=\s*(.*?)\s*$') {
            $list.Add([pscustomobject]@{ Key = $Matches[1]; Value = $Matches[2]; Help = ($help -join ' ').Trim(); Choices = $choices[$Matches[1]] })
            $help.Clear()
        } else { $help.Clear() }
    }
    $list
}
$Juego = Get-Content (Join-Path $PSScriptRoot 'donpollo-juego.json') -Raw -Encoding UTF8 | ConvertFrom-Json

function Get-LastSession {
    $logs = Join-Path $Root 'logs'
    $files = @('play.log.err', 'play.prev.log.err', 'play.log', 'play.prev.log') | ForEach-Object { Join-Path $logs $_ } |
        Where-Object { Test-Path $_ } | Sort-Object { (Get-Item $_).LastWriteTime } -Descending
    if (-not $files) { return $null }
    $f = $files | Where-Object { Select-String -Path $_ -Pattern ' ([5-9][0-9]{2}|[0-9]{4,}) draws/frame' -Quiet } | Select-Object -First 1
    if (-not $f) { $f = @($files)[0] }
    $fps = New-Object System.Collections.Generic.List[double]; $crash = $false
    foreach ($l in [IO.File]::ReadLines($f)) {
        if ($l -match ' ([0-9]+\.[0-9]) fps, .* ([0-9]+) draws/frame') { if ([int]$Matches[2] -gt 500) { $fps.Add([double]::Parse($Matches[1], $Inv)) } }
        elseif ($l -match 'unhandled exception') { $crash = $true }
    }
    $r = @{ When = (Get-Item $f).LastWriteTime; Crash = $crash; Median = $null }
    if ($fps.Count -ge 3) { $s = $fps | Sort-Object; $r.Median = $s[[int]($s.Count / 2)]; $r.Low = $s[[int]($s.Count * 0.05)]; $r.Minutes = [math]::Round($fps.Count * 5 / 60) }
    $r
}

[xml]$xaml = @'
<Window xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation"
        xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml"
        Title="Larp-Donpollo" Width="1280" Height="780" MinWidth="1080" MinHeight="680" WindowStyle="None" AllowsTransparency="True"
        Background="Transparent" WindowStartupLocation="CenterScreen" ResizeMode="CanResizeWithGrip"
        FontFamily="Segoe UI Variable Text, Segoe UI" FontSize="14" UseLayoutRounding="True" TextOptions.TextFormattingMode="Ideal">
  <Window.Resources>
    <SolidColorBrush x:Key="Tinta" Color="#F4F1F7"/>
    <SolidColorBrush x:Key="TintaSuave" Color="#C2BCCB"/>
    <SolidColorBrush x:Key="TintaTenue" Color="#9C95A8"/>
    <SolidColorBrush x:Key="Superficie" Color="#EB16141D"/>
    <SolidColorBrush x:Key="Linea" Color="#14FFFFFF"/>
    <SolidColorBrush x:Key="Borde" Color="#1FFFFFFF"/>
    <SolidColorBrush x:Key="Acento" Color="#FF8A5C"/>
    <LinearGradientBrush x:Key="Sodio" StartPoint="0,0" EndPoint="1,0">
      <GradientStop Color="#FFB347" Offset="0"/>
      <GradientStop Color="#FF5E8A" Offset="0.55"/>
      <GradientStop Color="#C04DFF" Offset="1"/>
    </LinearGradientBrush>

    <Style x:Key="Seg" TargetType="RadioButton">
      <Setter Property="Foreground" Value="{StaticResource TintaSuave}"/>
      <Setter Property="FontSize" Value="13"/>
      <Setter Property="Cursor" Value="Hand"/>
      <Setter Property="MinHeight" Value="28"/>
      <Setter Property="Template">
        <Setter.Value>
          <ControlTemplate TargetType="RadioButton">
            <Border x:Name="b" CornerRadius="7" Padding="12,5" Margin="2" Background="Transparent" BorderThickness="1" BorderBrush="Transparent">
              <TextBlock x:Name="t" Text="{TemplateBinding Content}" HorizontalAlignment="Center" VerticalAlignment="Center" FontWeight="Medium" Foreground="{TemplateBinding Foreground}"/>
            </Border>
            <ControlTemplate.Triggers>
              <Trigger Property="IsMouseOver" Value="True"><Setter TargetName="b" Property="Background" Value="#12FFFFFF"/></Trigger>
              <Trigger Property="IsKeyboardFocused" Value="True"><Setter TargetName="b" Property="BorderBrush" Value="#FF8A5C"/></Trigger>
              <Trigger Property="IsChecked" Value="True">
                <Setter TargetName="b" Property="Background" Value="#33FFFFFF"/>
                <Setter TargetName="t" Property="Foreground" Value="#FFFFFF"/>
                <Setter TargetName="t" Property="FontWeight" Value="SemiBold"/>
              </Trigger>
            </ControlTemplate.Triggers>
          </ControlTemplate>
        </Setter.Value>
      </Setter>
    </Style>

    <Style x:Key="Nav" TargetType="RadioButton">
      <Setter Property="Foreground" Value="{StaticResource TintaSuave}"/>
      <Setter Property="Cursor" Value="Hand"/>
      <Setter Property="Template">
        <Setter.Value>
          <ControlTemplate TargetType="RadioButton">
            <Border x:Name="b" CornerRadius="9" Padding="12,8" Margin="0,1" Background="Transparent" BorderThickness="1" BorderBrush="Transparent">
              <StackPanel Orientation="Horizontal">
                <TextBlock x:Name="i" Text="{TemplateBinding Tag}" FontFamily="Segoe Fluent Icons, Segoe MDL2 Assets" FontSize="15" Width="22" VerticalAlignment="Center" Foreground="{TemplateBinding Foreground}"/>
                <TextBlock x:Name="t" Text="{TemplateBinding Content}" Margin="10,0,0,0" FontSize="14" VerticalAlignment="Center" Foreground="{TemplateBinding Foreground}"/>
              </StackPanel>
            </Border>
            <ControlTemplate.Triggers>
              <Trigger Property="IsMouseOver" Value="True"><Setter TargetName="b" Property="Background" Value="#10FFFFFF"/></Trigger>
              <Trigger Property="IsKeyboardFocused" Value="True"><Setter TargetName="b" Property="BorderBrush" Value="#FF8A5C"/></Trigger>
              <Trigger Property="IsChecked" Value="True">
                <Setter TargetName="b" Property="Background" Value="#24FFFFFF"/>
                <Setter TargetName="t" Property="Foreground" Value="#FFFFFF"/>
                <Setter TargetName="t" Property="FontWeight" Value="SemiBold"/>
                <Setter TargetName="i" Property="Foreground" Value="#FF8A5C"/>
              </Trigger>
            </ControlTemplate.Triggers>
          </ControlTemplate>
        </Setter.Value>
      </Setter>
    </Style>

    <Style TargetType="ComboBoxItem">
      <Setter Property="Foreground" Value="{StaticResource Tinta}"/>
      <Setter Property="Template">
        <Setter.Value>
          <ControlTemplate TargetType="ComboBoxItem">
            <Border x:Name="b" Padding="10,6" CornerRadius="6" Margin="4,1" Background="Transparent"><ContentPresenter/></Border>
            <ControlTemplate.Triggers>
              <Trigger Property="IsHighlighted" Value="True"><Setter TargetName="b" Property="Background" Value="#2AFFFFFF"/></Trigger>
              <Trigger Property="IsSelected" Value="True"><Setter Property="Foreground" Value="#FF8A5C"/></Trigger>
            </ControlTemplate.Triggers>
          </ControlTemplate>
        </Setter.Value>
      </Setter>
    </Style>
    <Style TargetType="ComboBox">
      <Setter Property="Foreground" Value="{StaticResource Tinta}"/>
      <Setter Property="MinWidth" Value="180"/>
      <Setter Property="Height" Value="30"/>
      <Setter Property="Cursor" Value="Hand"/>
      <Setter Property="Template">
        <Setter.Value>
          <ControlTemplate TargetType="ComboBox">
            <Grid>
              <ToggleButton Focusable="False" IsChecked="{Binding IsDropDownOpen, Mode=TwoWay, RelativeSource={RelativeSource TemplatedParent}}">
                <ToggleButton.Template>
                  <ControlTemplate TargetType="ToggleButton">
                    <Border x:Name="b" CornerRadius="7" Background="#24FFFFFF" BorderBrush="#1FFFFFFF" BorderThickness="1">
                      <TextBlock Text="&#xE70D;" FontFamily="Segoe Fluent Icons, Segoe MDL2 Assets" FontSize="10" Foreground="#C2BCCB" HorizontalAlignment="Right" VerticalAlignment="Center" Margin="0,0,10,0"/>
                    </Border>
                    <ControlTemplate.Triggers>
                      <Trigger Property="IsMouseOver" Value="True"><Setter TargetName="b" Property="Background" Value="#33FFFFFF"/></Trigger>
                    </ControlTemplate.Triggers>
                  </ControlTemplate>
                </ToggleButton.Template>
              </ToggleButton>
              <ContentPresenter IsHitTestVisible="False" Content="{TemplateBinding SelectionBoxItem}" Margin="12,0,30,0" VerticalAlignment="Center"/>
              <Popup IsOpen="{TemplateBinding IsDropDownOpen}" Placement="Bottom" AllowsTransparency="True" Focusable="False" PopupAnimation="Fade">
                <Border Background="#F2201D29" BorderBrush="#26FFFFFF" BorderThickness="1" CornerRadius="10" Padding="0,4" Margin="0,4,0,0"
                        MinWidth="{Binding ActualWidth, RelativeSource={RelativeSource TemplatedParent}}" MaxHeight="320">
                  <ScrollViewer VerticalScrollBarVisibility="Auto"><ItemsPresenter/></ScrollViewer>
                </Border>
              </Popup>
            </Grid>
          </ControlTemplate>
        </Setter.Value>
      </Setter>
    </Style>
    <Style TargetType="TextBox">
      <Setter Property="Foreground" Value="{StaticResource Tinta}"/>
      <Setter Property="CaretBrush" Value="White"/>
      <Setter Property="Height" Value="30"/>
      <Setter Property="Template">
        <Setter.Value>
          <ControlTemplate TargetType="TextBox">
            <Border x:Name="b" CornerRadius="7" Background="#30000000" BorderBrush="#26FFFFFF" BorderThickness="1" Padding="9,0">
              <ScrollViewer x:Name="PART_ContentHost" VerticalAlignment="Center"/>
            </Border>
            <ControlTemplate.Triggers>
              <Trigger Property="IsKeyboardFocused" Value="True"><Setter TargetName="b" Property="BorderBrush" Value="#FF8A5C"/></Trigger>
            </ControlTemplate.Triggers>
          </ControlTemplate>
        </Setter.Value>
      </Setter>
    </Style>
    <Style x:Key="Boton" TargetType="Button">
      <Setter Property="Foreground" Value="{StaticResource Tinta}"/>
      <Setter Property="Cursor" Value="Hand"/>
      <Setter Property="Template">
        <Setter.Value>
          <ControlTemplate TargetType="Button">
            <Border x:Name="b" CornerRadius="7" Background="#26FFFFFF" Padding="14,6" MinHeight="30" BorderThickness="1" BorderBrush="Transparent">
              <ContentPresenter HorizontalAlignment="Center" VerticalAlignment="Center"/>
            </Border>
            <ControlTemplate.Triggers>
              <Trigger Property="IsMouseOver" Value="True"><Setter TargetName="b" Property="Background" Value="#3AFFFFFF"/></Trigger>
              <Trigger Property="IsKeyboardFocused" Value="True"><Setter TargetName="b" Property="BorderBrush" Value="#FF8A5C"/></Trigger>
            </ControlTemplate.Triggers>
          </ControlTemplate>
        </Setter.Value>
      </Setter>
    </Style>
    <Style x:Key="Ventana" TargetType="Button">
      <Setter Property="Cursor" Value="Hand"/>
      <Setter Property="Template">
        <Setter.Value>
          <ControlTemplate TargetType="Button">
            <Border x:Name="b" Width="30" Height="30" CornerRadius="15" Background="#1CFFFFFF">
              <TextBlock Text="{TemplateBinding Content}" Foreground="#E6FFFFFF" FontSize="11" HorizontalAlignment="Center" VerticalAlignment="Center" FontFamily="Segoe Fluent Icons, Segoe MDL2 Assets"/>
            </Border>
            <ControlTemplate.Triggers>
              <Trigger Property="IsMouseOver" Value="True"><Setter TargetName="b" Property="Background" Value="#38FFFFFF"/></Trigger>
            </ControlTemplate.Triggers>
          </ControlTemplate>
        </Setter.Value>
      </Setter>
    </Style>
    <Style TargetType="Slider">
      <Setter Property="Template">
        <Setter.Value>
          <ControlTemplate TargetType="Slider">
            <Grid Height="24">
              <Border Height="4" CornerRadius="2" Background="#33FFFFFF" VerticalAlignment="Center"/>
              <Track x:Name="PART_Track">
                <Track.DecreaseRepeatButton><RepeatButton Command="Slider.DecreaseLarge" Focusable="False"><RepeatButton.Template><ControlTemplate><Border Height="4" CornerRadius="2" Background="#FF8A5C"/></ControlTemplate></RepeatButton.Template></RepeatButton></Track.DecreaseRepeatButton>
                <Track.IncreaseRepeatButton><RepeatButton Command="Slider.IncreaseLarge" Focusable="False"><RepeatButton.Template><ControlTemplate><Border Background="Transparent"/></ControlTemplate></RepeatButton.Template></RepeatButton></Track.IncreaseRepeatButton>
                <Track.Thumb><Thumb Cursor="Hand"><Thumb.Template><ControlTemplate><Ellipse Width="20" Height="20" Fill="White"><Ellipse.Effect><DropShadowEffect BlurRadius="8" ShadowDepth="1" Opacity="0.4"/></Ellipse.Effect></Ellipse></ControlTemplate></Thumb.Template></Thumb></Track.Thumb>
              </Track>
            </Grid>
          </ControlTemplate>
        </Setter.Value>
      </Setter>
    </Style>
  </Window.Resources>

  <Border x:Name="Marco" CornerRadius="16" ClipToBounds="True" RenderTransformOrigin="0.5,0.5" Opacity="0" Background="#0B0A10">
    <Border.RenderTransform><ScaleTransform x:Name="MarcoEscala" ScaleX="0.97" ScaleY="0.97"/></Border.RenderTransform>
    <Grid>
      <Grid>
        <Grid.Background>
          <LinearGradientBrush StartPoint="0,0" EndPoint="0,1">
            <GradientStop Color="#0E0B1E" Offset="0"/><GradientStop Color="#2A1240" Offset="0.45"/>
            <GradientStop Color="#7A2350" Offset="0.72"/><GradientStop Color="#E0683C" Offset="0.86"/>
            <GradientStop Color="#1A0F14" Offset="0.87"/><GradientStop Color="#0B0A10" Offset="1"/>
          </LinearGradientBrush>
        </Grid.Background>
        <Ellipse x:Name="Sol" Width="560" Height="560" HorizontalAlignment="Right" VerticalAlignment="Bottom" Margin="0,0,160,-110" Opacity="0.85">
          <Ellipse.Fill><RadialGradientBrush><GradientStop Color="#FFD27A" Offset="0"/><GradientStop Color="#C8FF7A5C" Offset="0.35"/><GradientStop Color="#00FF4F7A" Offset="1"/></RadialGradientBrush></Ellipse.Fill>
          <Ellipse.RenderTransform><TranslateTransform x:Name="SolY"/></Ellipse.RenderTransform>
        </Ellipse>
      </Grid>
      <Image x:Name="FotoA" Stretch="UniformToFill" Opacity="0" RenderTransformOrigin="0.5,0.5"><Image.RenderTransform><ScaleTransform/></Image.RenderTransform></Image>
      <Image x:Name="FotoB" Stretch="UniformToFill" Opacity="0" RenderTransformOrigin="0.5,0.5"><Image.RenderTransform><ScaleTransform/></Image.RenderTransform></Image>
      <Rectangle IsHitTestVisible="False">
        <Rectangle.Fill>
          <LinearGradientBrush StartPoint="0,0" EndPoint="1,0">
            <GradientStop Color="#F00B0A10" Offset="0"/><GradientStop Color="#A60B0A10" Offset="0.35"/>
            <GradientStop Color="#330B0A10" Offset="0.7"/><GradientStop Color="#660B0A10" Offset="1"/>
          </LinearGradientBrush>
        </Rectangle.Fill>
      </Rectangle>
      <Rectangle IsHitTestVisible="False">
        <Rectangle.Fill><LinearGradientBrush StartPoint="0,0" EndPoint="0,1"><GradientStop Color="#00000000" Offset="0.55"/><GradientStop Color="#CC0B0A10" Offset="1"/></LinearGradientBrush></Rectangle.Fill>
      </Rectangle>

      <Grid>
        <Grid.ColumnDefinitions><ColumnDefinition Width="236"/><ColumnDefinition Width="*"/></Grid.ColumnDefinitions>

        <Border x:Name="Barra" Grid.Column="0" Margin="12" CornerRadius="14" Background="#8C14121B" BorderBrush="{StaticResource Borde}" BorderThickness="1" Opacity="0">
          <Border.RenderTransform><TranslateTransform X="-20"/></Border.RenderTransform>
          <DockPanel Margin="12,14,12,14">
            <StackPanel DockPanel.Dock="Top" Margin="8,4,0,22">
              <TextBlock FontFamily="Bahnschrift" FontStretch="Condensed" FontWeight="Bold" FontSize="26" Foreground="White"><Run Text="GTA "/><Run Text="VI" Foreground="{StaticResource Sodio}"/></TextBlock>
              <TextBlock x:Name="Version" Foreground="{StaticResource TintaTenue}" FontSize="12" Margin="0,2,0,0"/>
            </StackPanel>
            <TextBlock x:Name="ConsolaChip" DockPanel.Dock="Bottom" Foreground="{StaticResource TintaTenue}" FontSize="12" Margin="12,0,0,0"/>
            <StackPanel>
              <RadioButton GroupName="nav" x:Name="NavInicio" Style="{StaticResource Nav}" Tag="&#xE768;" Content="Jugar" IsChecked="True"/>
              <TextBlock Text="Ajustes" Foreground="{StaticResource TintaTenue}" FontSize="12" FontWeight="SemiBold" Margin="12,16,0,6"/>
              <RadioButton GroupName="nav" x:Name="NavImagen" Style="{StaticResource Nav}" Tag="&#xE7F4;" Content="Imagen"/>
              <RadioButton GroupName="nav" x:Name="NavMundo" Style="{StaticResource Nav}" Tag="&#xE909;" Content="Mundo"/>
              <RadioButton GroupName="nav" x:Name="NavRend" Style="{StaticResource Nav}" Tag="&#xE9D9;" Content="Rendimiento"/>
              <TextBlock Text="Avanzado" Foreground="{StaticResource TintaTenue}" FontSize="12" FontWeight="SemiBold" Margin="12,16,0,6"/>
              <RadioButton GroupName="nav" x:Name="NavLarp" Style="{StaticResource Nav}" Tag="&#xE713;" Content="Opciones de larp"/>
              <RadioButton GroupName="nav" x:Name="NavJuego" Style="{StaticResource Nav}" Tag="&#xE7FC;" Content="Ajustes del juego"/>
              <RadioButton GroupName="nav" x:Name="NavMods" Style="{StaticResource Nav}" Tag="&#xE74C;" Content="Mods"/>
              <RadioButton GroupName="nav" x:Name="NavConfig" Style="{StaticResource Nav}" Tag="&#xE8B7;" Content="Configuración"/>
            </StackPanel>
          </DockPanel>
        </Border>

        <Grid Grid.Column="1">
          <Grid x:Name="PagInicio" Margin="44,0,48,44">
            <StackPanel VerticalAlignment="Bottom">
              <TextBlock x:Name="Sobre" Foreground="{StaticResource TintaSuave}" FontSize="12" FontWeight="SemiBold" Opacity="0"><TextBlock.RenderTransform><TranslateTransform Y="14"/></TextBlock.RenderTransform></TextBlock>
              <TextBlock x:Name="Titulo" FontFamily="Bahnschrift" FontStretch="Condensed" FontWeight="Bold" FontSize="96" Foreground="White" Margin="-4,6,0,0" LineHeight="86" LineStackingStrategy="BlockLineHeight" Opacity="0">
                <TextBlock.RenderTransform><TranslateTransform Y="22"/></TextBlock.RenderTransform>
                <Run Text="GRAND THEFT"/><LineBreak/><Run Text="AUTO "/><Run Text="VI" Foreground="{StaticResource Sodio}"/>
              </TextBlock>
              <TextBlock x:Name="Estado" Foreground="{StaticResource TintaSuave}" FontSize="15" Margin="0,18,0,0" Opacity="0" TextWrapping="Wrap"><TextBlock.RenderTransform><TranslateTransform Y="14"/></TextBlock.RenderTransform></TextBlock>
              <Grid x:Name="FilaJugar" Margin="0,30,0,0" Opacity="0" HorizontalAlignment="Left">
                <Grid.RenderTransform><TranslateTransform Y="14"/></Grid.RenderTransform>
                <Border x:Name="Halo" CornerRadius="34" Background="{StaticResource Sodio}" Margin="8,12,8,-4" Opacity="0.45"><Border.Effect><BlurEffect Radius="34"/></Border.Effect></Border>
                <Button x:Name="BtnJugar" Cursor="Hand" RenderTransformOrigin="0.5,0.5" AutomationProperties.Name="Jugar">
                  <Button.RenderTransform><ScaleTransform x:Name="JugarEscala"/></Button.RenderTransform>
                  <Button.Template>
                    <ControlTemplate TargetType="Button">
                      <Border x:Name="b" CornerRadius="32" Background="{StaticResource Sodio}" Padding="44,18,52,18" BorderBrush="White" BorderThickness="0">
                        <StackPanel Orientation="Horizontal">
                          <Path Data="M0,0 L14,8 L0,16 Z" Fill="White" VerticalAlignment="Center" Margin="2,0,16,0"/>
                          <TextBlock Text="{TemplateBinding Content}" Foreground="White" FontSize="20" FontWeight="SemiBold"/>
                        </StackPanel>
                      </Border>
                      <ControlTemplate.Triggers><Trigger Property="IsKeyboardFocused" Value="True"><Setter TargetName="b" Property="BorderThickness" Value="2"/></Trigger></ControlTemplate.Triggers>
                    </ControlTemplate>
                  </Button.Template>
                  Jugar
                </Button>
              </Grid>
              <TextBlock x:Name="Sesion" Foreground="{StaticResource TintaTenue}" FontSize="13" Margin="4,22,0,0" Opacity="0" TextWrapping="Wrap"/>
            </StackPanel>
          </Grid>

          <Border x:Name="PagAjustes" Margin="4,12,12,12" CornerRadius="14" Background="{StaticResource Superficie}" BorderBrush="{StaticResource Linea}" BorderThickness="1" Visibility="Collapsed">
            <Border.RenderTransform><TranslateTransform x:Name="AjustesX"/></Border.RenderTransform>
            <DockPanel>
              <StackPanel DockPanel.Dock="Top" Margin="36,30,36,8">
                <TextBlock x:Name="PagTitulo" Foreground="White" FontSize="26" FontWeight="SemiBold"/>
                <TextBlock x:Name="PagSub" Foreground="{StaticResource TintaTenue}" FontSize="13" Margin="0,4,0,0" TextWrapping="Wrap"/>
                <Grid x:Name="BuscarFila" Margin="0,14,0,0" Visibility="Collapsed" HorizontalAlignment="Left" Width="340">
                  <TextBox x:Name="Buscar" Padding="22,0,0,0"/>
                  <TextBlock Text="&#xE721;" FontFamily="Segoe Fluent Icons, Segoe MDL2 Assets" FontSize="12" Foreground="#9C95A8" VerticalAlignment="Center" Margin="10,0,0,0" IsHitTestVisible="False"/>
                </Grid>
              </StackPanel>
              <ScrollViewer x:Name="Scroll" VerticalScrollBarVisibility="Auto" Margin="0,0,6,0">
                <StackPanel x:Name="Filas" Margin="36,6,30,36"/>
              </ScrollViewer>
            </DockPanel>
          </Border>
        </Grid>
      </Grid>

      <Grid x:Name="Arrastre" Height="44" VerticalAlignment="Top" Background="Transparent" Margin="250,0,0,0">
        <StackPanel Orientation="Horizontal" HorizontalAlignment="Right" Margin="0,12,18,0">
          <Button x:Name="BtnMin" Style="{StaticResource Ventana}" Content="&#xE921;" Margin="0,0,8,0" AutomationProperties.Name="Minimizar"/>
          <Button x:Name="BtnCerrar" Style="{StaticResource Ventana}" Content="&#xE8BB;" AutomationProperties.Name="Cerrar"/>
        </StackPanel>
      </Grid>
      <Rectangle x:Name="Horizonte" Height="2" VerticalAlignment="Bottom" Fill="{StaticResource Sodio}" Opacity="0" RenderTransformOrigin="0.5,0.5" IsHitTestVisible="False">
        <Rectangle.RenderTransform><ScaleTransform x:Name="HorizonteEscala" ScaleX="0"/></Rectangle.RenderTransform>
      </Rectangle>
    </Grid>
  </Border>
</Window>
'@

$win = [Windows.Markup.XamlReader]::Load((New-Object System.Xml.XmlNodeReader $xaml))
$ui = @{}
foreach ($n in $xaml.SelectNodes('//*[@*[local-name()="Name"]]')) {
    $a = $n.Attributes | Where-Object { $_.LocalName -eq 'Name' } | Select-Object -First 1
    if ($a) { $ui[$a.Value] = $win.FindName($a.Value) }
}
$R = $win.Resources
Convert-Tree $win
$BC = New-Object Windows.Media.BrushConverter

$EaseOut = New-Object Windows.Media.Animation.CubicEase -Property @{ EasingMode = 'EaseOut' }
$EaseInOut = New-Object Windows.Media.Animation.SineEase -Property @{ EasingMode = 'EaseInOut' }
function Start-Anim($target, $prop, [double]$to, [int]$ms, [int]$delay = 0, $ease = $EaseOut, [double]$from = [double]::NaN, [switch]$Forever) {
    if (-not $Motion) { if ($Forever) { return }; $ms = 1; $delay = 0 }
    $a = New-Object Windows.Media.Animation.DoubleAnimation
    $a.To = $to
    if (-not [double]::IsNaN($from)) { $a.From = $from }
    $a.Duration = [TimeSpan]::FromMilliseconds([math]::Max($ms, 1))
    $a.BeginTime = [TimeSpan]::FromMilliseconds($delay)
    $a.EasingFunction = $ease
    if ($Forever) { $a.AutoReverse = $true; $a.RepeatBehavior = [Windows.Media.Animation.RepeatBehavior]::Forever }
    $target.BeginAnimation($prop, $a)
}
$OP = [Windows.UIElement]::OpacityProperty
$TY = [Windows.Media.TranslateTransform]::YProperty
$TX = [Windows.Media.TranslateTransform]::XProperty
$SX = [Windows.Media.ScaleTransform]::ScaleXProperty
$SY = [Windows.Media.ScaleTransform]::ScaleYProperty

function New-Text([string]$t, [double]$size, $brush, [string]$weight = 'Normal') {
    $b = New-Object Windows.Controls.TextBlock
    $b.Text = $t; $b.FontSize = $size; $b.Foreground = $brush; $b.FontWeight = $weight; $b.TextWrapping = 'Wrap'
    $b
}
function Add-Header([string]$t) {
    $h = New-Text $t.ToUpper() 11 $R['TintaTenue'] 'SemiBold'
    $h.Margin = '6,22,0,8'
    [void]$ui.Filas.Children.Add($h)
    $g = New-Object Windows.Controls.Border
    $g.CornerRadius = 12; $g.Background = $BC.ConvertFrom('#12FFFFFF'); $g.BorderBrush = $R['Linea']; $g.BorderThickness = 1
    $sp = New-Object Windows.Controls.StackPanel
    $g.Child = $sp
    [void]$ui.Filas.Children.Add($g)
    $script:grupo = $sp
}
function Add-Row([string]$label, [string]$help, $control, [switch]$Below, [string]$search = '') {
    $row = New-Object Windows.Controls.Grid
    $row.Margin = '18,12,18,12'
    $row.Tag = ($label + ' ' + $help + ' ' + $search).ToLower()
    $left = New-Object Windows.Controls.StackPanel
    [void]$left.Children.Add((New-Text $label 14 $R['Tinta'] 'Medium'))
    if ($help) { $h = New-Text $help 12 $R['TintaTenue']; $h.Margin = '0,3,0,0'; [void]$left.Children.Add($h) }
    if ($Below) {
        $sp = New-Object Windows.Controls.StackPanel
        [void]$sp.Children.Add($left)
        $control.Margin = '0,10,0,0'; $control.HorizontalAlignment = 'Left'
        [void]$sp.Children.Add($control)
        [void]$row.Children.Add($sp)
    } else {
        $c1 = New-Object Windows.Controls.ColumnDefinition; $c1.Width = '*'
        $c2 = New-Object Windows.Controls.ColumnDefinition; $c2.Width = 'Auto'
        $row.ColumnDefinitions.Add($c1); $row.ColumnDefinitions.Add($c2)
        $left.Margin = '0,0,24,0'
        [void]$row.Children.Add($left)
        [Windows.Controls.Grid]::SetColumn($control, 1)
        $control.VerticalAlignment = 'Center'
        [void]$row.Children.Add($control)
    }
    if ($script:grupo.Children.Count -gt 0) {
        $sep = New-Object Windows.Controls.Border
        $sep.Height = 1; $sep.Background = $R['Linea']; $sep.Margin = '18,0,0,0'
        [void]$script:grupo.Children.Add($sep)
    }
    [void]$script:grupo.Children.Add($row)
}
function New-Choice($items, [string]$current, [scriptblock]$onPick) {
    $len = 0; foreach ($it in $items) { $len += $it[1].Length }
    if ($items.Count -le 4 -and $len -le 34) {
        $carril = New-Object Windows.Controls.Border
        $carril.CornerRadius = 9; $carril.Background = $BC.ConvertFrom('#30000000'); $carril.BorderBrush = $R['Borde']; $carril.BorderThickness = 1
        $sp = New-Object Windows.Controls.StackPanel; $sp.Orientation = 'Horizontal'
        $grp = [guid]::NewGuid().ToString()
        foreach ($it in $items) {
            $rb = New-Object Windows.Controls.RadioButton
            $rb.Style = $R['Seg']; $rb.GroupName = $grp; $rb.Content = $it[1]; $rb.Tag = $it[0]
            if ($it[0] -eq $current) { $rb.IsChecked = $true }
            $rb.Add_Checked({ param($s, $e) & $onPick $s.Tag }.GetNewClosure())
            [void]$sp.Children.Add($rb)
        }
        $carril.Child = $sp
        return $carril
    }
    $cb = New-Object Windows.Controls.ComboBox
    foreach ($it in $items) {
        $ci = New-Object Windows.Controls.ComboBoxItem
        $ci.Content = $it[1]; $ci.Tag = $it[0]
        [void]$cb.Items.Add($ci)
        if ($it[0] -eq $current) { $cb.SelectedItem = $ci }
    }
    if (-not $cb.SelectedItem -and $current) {
        $ci = New-Object Windows.Controls.ComboBoxItem; $ci.Content = $current; $ci.Tag = $current
        [void]$cb.Items.Add($ci); $cb.SelectedItem = $ci
    }
    $cb.Add_SelectionChanged({ param($s, $e) if ($s.SelectedItem) { & $onPick $s.SelectedItem.Tag } }.GetNewClosure())
    $cb
}
function New-Slider([double]$value, [double]$min, [double]$max, [double]$step, [scriptblock]$fmt, [scriptblock]$onSet) {
    $g = New-Object Windows.Controls.StackPanel; $g.Orientation = 'Horizontal'
    $sl = New-Object Windows.Controls.Slider
    $sl.Minimum = $min; $sl.Maximum = $max; $sl.TickFrequency = $step; $sl.IsSnapToTickEnabled = $true; $sl.SmallChange = $step; $sl.LargeChange = $step * 2
    $sl.Width = 240; $sl.Value = $value
    $lbl = New-Text (& $fmt $value) 13 $R['TintaSuave']; $lbl.Width = 110; $lbl.Margin = '14,0,0,0'; $lbl.VerticalAlignment = 'Center'
    $sl.Add_ValueChanged({ param($s, $e) $lbl.Text = & $fmt $s.Value }.GetNewClosure())
    $sl.Add_PreviewMouseUp({ param($s, $e) & $onSet $s.Value }.GetNewClosure())
    $sl.Add_KeyUp({ param($s, $e) & $onSet $s.Value }.GetNewClosure())
    [void]$g.Children.Add($sl); [void]$g.Children.Add($lbl)
    $g
}
function Show-Saved { $ui.PagSub.Text = $script:sub + (T '  ·  Guardado') }

function Opt([string]$k, [string]$def = 'default') { Get-IniValue $OptIni $k $def }
function SetOpt([string]$k, [string]$v) { Set-IniValue $OptIni $k $v; Show-Saved }
function Juego([string]$k, [string]$def) { Get-IniValue $SetIni $k $def }
function SetJuego([string]$k, $v, [string]$section = 'picture') { Set-IniValue $SetIni $k $v $section; Show-Saved }
function Get-GameDir { if (Test-Path $GameDirFile) { (Get-Content $GameDirFile -Raw -Encoding UTF8).Trim().TrimStart([char]0xFEFF) } else { '' } }
function Get-Consola { if ((Test-Path $ConsoleFile) -and ((Get-Content $ConsoleFile -Raw).Trim() -eq 'x')) { 'x' } else { 's' } }

# Instala un mod de un clic: busca la última versión en GitHub, avisa nombre y tamaño, baja en segundo plano y copia a mods.
function Install-Mod([string]$repo, [string]$pat, [string]$nom, $btn, [string]$ModsDir) {
    [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
    try {
        $rel = Invoke-RestMethod -UseBasicParsing -Headers @{ 'User-Agent' = 'Larp-Donpollo' } "https://api.github.com/repos/$repo/releases/latest"
    } catch { [Windows.MessageBox]::Show((((T 'No pude consultar {0} en GitHub.') -f $repo) + "`n$($_.Exception.Message)"), 'Mods') | Out-Null; return }
    $a = @($rel.assets | Where-Object { $_.name -match $pat }) | Select-Object -First 1
    if (-not $a) { [Windows.MessageBox]::Show(((T 'La versión {0} no trae un archivo para PC.') -f $rel.tag_name), 'Mods') | Out-Null; return }
    $msg = (T 'Instalar {1} {2}\n\nArchivo: {3}\nTamaño: {0:N1} MB\nDe: github.com/{4}\n\nLos mods de terceros corren dentro del juego. Instalalos solo si confiás en el autor.') -f ($a.size / 1MB), $nom, $rel.tag_name, $a.name, $repo
    if ([Windows.MessageBox]::Show($msg, 'Mods', 'OKCancel') -ne 'OK') { return }
    $tmpDir = Join-Path $env:TEMP ('donpollo-mod-' + [guid]::NewGuid()); New-Item -ItemType Directory -Force $tmpDir | Out-Null
    $file = Join-Path $tmpDir $a.name
    $ps = [powershell]::Create().AddScript({ param($u, $f) $w = New-Object Net.WebClient; $w.Headers.Add('User-Agent', 'Larp-Donpollo'); $w.DownloadFile($u, $f) }).AddArgument($a.browser_download_url).AddArgument($file)
    $h = $ps.BeginInvoke()
    $btn.IsEnabled = $false; $total = [double]$a.size
    $tm = New-Object Windows.Threading.DispatcherTimer; $tm.Interval = [TimeSpan]::FromMilliseconds(300)
    $tm.Add_Tick({
        if (-not $h.IsCompleted) {
            $got = if (Test-Path $file) { (Get-Item $file).Length } else { 0 }
            $btn.Content = '{0:0}%' -f (100 * $got / [math]::Max($total, 1)); return
        }
        $tm.Stop()
        try {
            $ps.EndInvoke($h) | Out-Null
            if ($file -like '*.zip') {
                $x = Join-Path $tmpDir 'x'; Expand-Archive -LiteralPath $file -DestinationPath $x -Force
                $mods = @(Get-ChildItem $x -Recurse -Directory -Filter mods | Select-Object -First 1)
                $src = if ($mods) { $mods[0].FullName } else { $x }
                Get-ChildItem $src -Recurse -File | ForEach-Object {
                    $rel2 = $_.FullName.Substring($src.Length).TrimStart('\')
                    $dst = Join-Path $ModsDir $rel2
                    New-Item -ItemType Directory -Force (Split-Path $dst) | Out-Null
                    Copy-Item $_.FullName $dst -Force
                }
            } else { Copy-Item $file $ModsDir -Force }
            $btn.Content = (T 'Instalado')
        } catch { $btn.Content = (T 'Falló'); $btn.IsEnabled = $true; [Windows.MessageBox]::Show((((T 'No se pudo instalar {0}.') -f $nom) + "`n$($_.Exception.Message)"), 'Mods') | Out-Null }
        finally { $ps.Dispose(); Remove-Item $tmpDir -Recurse -Force -ErrorAction SilentlyContinue }
    }.GetNewClosure())
    $tm.Start()
}

# Idea de ViceCrash y ViceMon: lee el registro de la última partida y explica cómo cerró y cuánta memoria usó.
function Get-Diagnostico {
    $logs = Join-Path $Root 'logs'
    $log = @('play.log', 'play.prev.log') | ForEach-Object { Join-Path $logs $_ } | Where-Object { Test-Path $_ } | Select-Object -First 1
    $r = @{ Cierre = (T 'No hay registro de una partida.'); Memoria = (T 'Sin datos.'); Disco = (T 'Sin datos.') }
    if (-not $log) { return $r }
    $txt = [IO.File]::ReadAllText($log) -replace "\x1b\[[0-9;]*m", ''
    $codigos = [ordered]@{
        '887A0005' = 'La placa de video se colgó (device removed). Casi siempre es memoria de video llena: bajá el presupuesto de streaming o las texturas.'
        '887A0006' = 'La placa dejó de responder (GPU hang). Puede ser el driver o el ray tracing.'
        'C0000005' = 'Acceso inválido a memoria. Si pasa al compilar shaders, es el compilador de AMD.'
        'C0000409' = 'El juego abortó al reservar memoria (suele ser el agua).'
        '80000003' = 'Falta memoria o un archivo está incompleto (por ejemplo ttdb_graphics.ttpf).'
    }
    $r.Cierre = (T 'Cerró sin error registrado.')
    foreach ($k in $codigos.Keys) { if ($txt -match "(?i)0x$k") { $r.Cierre = "0x$k · " + $codigos[$k]; break } }
    $m = [regex]::Matches($txt, 'card memory summary.*?card_mb=(\d+).*?budget_mb=(\d+)')
    if ($m.Count) {
        $pico = 0; $bud = 0
        foreach ($x in $m) { $c = [int]$x.Groups[1].Value; if ($c -gt $pico) { $pico = $c; $bud = [int]$x.Groups[2].Value } }
        $r.Memoria = ((T 'Pico de {0} MB sobre {1} MB disponibles') -f $pico, $bud) + $(if ($pico -gt $bud) { (T '. Se pasó del límite: ahí suele crashear.') } else { (T '. Quedó dentro del límite.') })
    }
    $fu = [regex]::Matches($txt, 'file usage since the start[^\r\n]*')
    $s = if ($fu.Count) { [regex]::Matches($fu[$fu.Count - 1].Value, '\((\d+) over 50 ms\)') } else { @() }
    if ($s.Count) { $tot = 0; foreach ($x in $s) { $tot += [int]$x.Groups[1].Value }; $r.Disco = ((T '{0} lecturas tardaron más de 50 ms. Muchas indican un disco lento: texturas que parpadean.') -f $tot) }
    $r
}

# Memoria de video que usan ahora los otros programas (contador "GPU Process Memory" de Windows).
# No ahorra nada: explica picos cuando Discord, el navegador u OBS ocupan margen de la placa.
function Get-VramOtros {
    try {
        $s = (Get-Counter '\GPU Process Memory(*)\Dedicated Usage' -ErrorAction Stop).CounterSamples
    } catch { return (T 'Windows no dio el dato.') }
    $por = @{}
    foreach ($x in $s) {
        if ($x.InstanceName -notmatch 'pid_(\d+)_') { continue }
        $p = Get-Process -Id ([int]$Matches[1]) -ErrorAction SilentlyContinue
        $n = if ($p) { $p.ProcessName } else { '?' }
        if ($n -eq 'larp') { continue }
        $por[$n] = [double]$por[$n] + $x.CookedValue
    }
    $tot = [math]::Round((($por.Values | Measure-Object -Sum).Sum) / 1MB)
    $top = $por.GetEnumerator() | Where-Object { $_.Value -ge 30MB } | Sort-Object Value -Descending | Select-Object -First 5 |
        ForEach-Object { '{0} {1}' -f $_.Key, [math]::Round($_.Value / 1MB) }
    $txt = (T 'Ahora: {0} MB en otros programas') -f $tot
    if ($top) { $txt += ' (' + ($top -join ', ') + ' MB)' }
    if ($tot -ge 700) { $txt += (T '. Cerrá los que no uses antes de jugar: es margen que le falta al juego.') } else { $txt += '.' }
    $txt
}

# ---- Presets por memoria de video (8 / 12 / 16 GB) ----
$PresetFile = Join-Path $Root 'preset.txt'
function Get-VramGB {
    # El registro guarda la memoria real (qwMemorySize); WMI se corta en 4 GB.
    $max = 0
    $base = 'HKLM:\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}'
    Get-ChildItem $base -ErrorAction SilentlyContinue | ForEach-Object {
        $v = (Get-ItemProperty $_.PSPath -Name 'HardwareInformation.qwMemorySize' -ErrorAction SilentlyContinue).'HardwareInformation.qwMemorySize'
        if ($v -and [double]$v -gt $max) { $max = [double]$v }
    }
    if ($max -le 0) {
        Get-CimInstance Win32_VideoController -ErrorAction SilentlyContinue | ForEach-Object { if ([double]$_.AdapterRAM -gt $max) { $max = [double]$_.AdapterRAM } }
    }
    [math]::Round($max / 1GB)
}
function Get-RamGB { [math]::Round(((Get-CimInstance Win32_ComputerSystem -ErrorAction SilentlyContinue).TotalPhysicalMemory) / 1GB) }
# Con 16 GB de RAM o menos: Series S y menos memoria de streaming, sin importar la placa.
function Test-PocaRam { (Get-RamGB) -le 20 }
function Get-PresetKey([int]$tier) { if (Test-PocaRam) { "${tier}r" } else { "$tier" } }
# ---- Modo HDD: se activa solo si la carpeta del juego está en un disco rígido ----
$HddFile = Join-Path $Root 'disco.txt'
function Test-JuegoEnHdd([string]$dir) {
    if (-not $dir -or -not (Test-Path $dir)) { return $false }
    if (Test-Path $HddFile) { $c = (Get-Content $HddFile -Raw).Trim() -split '\|', 2; if ($c.Count -eq 2 -and $c[1] -eq $dir) { return $c[0] -eq 'hdd' } }
    $tipo = 'ssd'
    try {
        $letra = (Resolve-Path $dir).Path.Substring(0, 1)
        $pd = Get-PhysicalDisk | Where-Object DeviceId -eq "$((Get-Partition -DriveLetter $letra -ErrorAction Stop).DiskNumber)"
        if ("$($pd.MediaType)" -eq 'HDD') { $tipo = 'hdd' }
        elseif ("$($pd.MediaType)" -ne 'SSD') {
            # Windows no sabe (cajas USB): 32 lecturas chicas al azar sobre un archivo grande del juego.
            $f = Get-ChildItem $dir -Filter *.rpf -Recurse -ErrorAction SilentlyContinue | Sort-Object Length -Descending | Select-Object -First 1
            if ($f -and $f.Length -gt 64MB) {
                $fs = [IO.FileStream]::new($f.FullName, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::ReadWrite, 4096, [IO.FileOptions]0x20000000)
                $buf = New-Object byte[] 4096; $rnd = New-Object Random; $sw = [Diagnostics.Stopwatch]::StartNew()
                for ($i = 0; $i -lt 32; $i++) { $fs.Position = [int64]($rnd.NextDouble() * ($f.Length - 8192)) -band -4096; [void]$fs.Read($buf, 0, 4096) }
                $fs.Close(); if ($sw.Elapsed.TotalMilliseconds / 32 -gt 4) { $tipo = 'hdd' }
            }
        }
    } catch { }
    Set-Content -Path $HddFile -Value "$tipo|$dir" -NoNewline
    $tipo -eq 'hdd'
}
# hdd-modo.txt con "on" u "off" fuerza el modo (para comparar); sin ese archivo, automático.
function Update-HddMode {
    $forzado = Join-Path $Root 'hdd-modo.txt'
    $v = if (Test-Path $forzado) { (Get-Content $forzado -Raw).Trim().ToLowerInvariant() } else { '' }
    if ($v -notin 'on', 'off') { $v = if (Test-JuegoEnHdd (Get-GameDir)) { 'on' } else { 'off' } }
    Set-IniValue $OptIni 'hdd_mode' $v
}

function Get-PresetTier([double]$gb) { if ($gb -ge 15) { 16 } elseif ($gb -ge 11) { 12 } else { 8 } }
function Get-PresetChoice { if (Test-Path $PresetFile) { ((Get-Content $PresetFile -Raw) -split ':')[0].Trim() } else { 'auto' } }
function Set-Preset([int]$tier, [string]$choice) {
    $p = switch ($tier) {
        16 { @{ cons = 'x'; tex = 'full'; gi = 'high'; refl = 'high'; up = 'quality'; budget = '5000'; crowd = '1.0' } }
        12 { @{ cons = 'x'; tex = 'full'; gi = 'medium'; refl = 'medium'; up = 'balanced'; budget = '4000'; crowd = '1.0' } }
        default { @{ cons = 's'; tex = '1 level down'; gi = 'low'; refl = 'low'; up = 'performance'; budget = '3000'; crowd = '0.7' } }
    }
    if (Test-PocaRam) { $p.cons = 's'; $p.crowd = '0.7'; if ([int]$p.budget -gt 2000) { $p.budget = '2000' } }
    Set-Content -Path $ConsoleFile -Value $p.cons -NoNewline
    Set-IniValue $SetIni 'texture_detail' $p.tex 'picture'
    Set-IniValue $SetIni 'global_illumination_quality' $p.gi 'picture'
    Set-IniValue $SetIni 'reflection_quality' $p.refl 'picture'
    Set-IniValue $SetIni 'upscaler' 'fsr' 'picture'
    Set-IniValue $SetIni 'upscaler_mode' $p.up 'picture'
    Set-IniValue $SetIni 'frame_generator' 'fsr' 'picture'
    Set-IniValue $SetIni 'frame_generation' '2x' 'picture'
    Set-IniValue $OptIni 'frame_rate' '30'
    Set-IniValue $OptIni 'stream_budget' $p.budget
    Set-IniValue $OptIni 'crowd_density' $p.crowd
    Set-IniValue $OptIni 'traffic_density' $p.crowd
    Set-Content -Path $PresetFile -Value "${choice}:$(Get-PresetKey $tier)" -NoNewline
}
# Antes de jugar: en automático, aplica el preset de la placa si todavía no se aplicó para esa memoria.
function Use-AutoPreset {
    if ((Get-PresetChoice) -ne 'auto') { return }
    $tier = Get-PresetTier (Get-VramGB)
    $hecho = if (Test-Path $PresetFile) { ((Get-Content $PresetFile -Raw) -split ':')[1] } else { '' }
    if ((Get-PresetKey $tier) -ne "$hecho".Trim()) { Set-Preset $tier 'auto' }
}

function Show-Page([string]$name) {
    $ui.Filas.Children.Clear(); $script:grupo = $null
    $ui.BuscarFila.Visibility = 'Collapsed'; $ui.Buscar.Text = ''
    switch ($name) {
        'Imagen' {
            $ui.PagTitulo.Text = (T 'Imagen'); $script:sub = (T 'Cómo se ve y cuántos cuadros apunta el juego. Se guarda al tocar.')
            Add-Header (T 'Preset según tu placa')
            $vram = Get-VramGB; $auto = Get-PresetTier $vram
            Add-Row 'Preset' (((T 'Tu placa tiene {0} GB de memoria de video: el automático usa el de {1} GB. Cambia consola, calidad, escalado y memoria de texturas.') -f $vram, $auto) + $(if (Test-PocaRam) { (T ' Tenés {0} GB de RAM: se usa Series S y menos streaming; cerrá el navegador y otros programas antes de jugar.') -f (Get-RamGB) })) (New-Choice @(@('auto', ((T 'Automático ({0} GB)') -f $auto)), @('8', '8 GB'), @('12', '12 GB'), @('16', '16 GB')) (Get-PresetChoice) { param($v) if ($v -eq 'auto') { Set-Preset (Get-PresetTier (Get-VramGB)) 'auto' } else { Set-Preset ([int]$v) $v }; Update-Estado; Show-Page 'Imagen'; Show-Saved })
            Add-Header (T 'Fluidez')
            Add-Row (T 'Cuadros por segundo') (T 'Con 30 fijos y el frame generation se ven 60 parejos.') (New-Choice @(@('30', '30'), @('40', '40'), @('60', '60'), @('default', (T 'Del juego'))) (Opt 'frame_rate') { param($v) SetOpt 'frame_rate' $v })
            Add-Row 'Frame generation' (T 'Inventa un cuadro entre cada par: el doble de fluidez.') (New-Choice @(@('off', (T 'Apagado')), @('2x', '2x')) (Juego 'frame_generation' 'off') { param($v) SetJuego 'frame_generation' $v })
            Add-Row (T 'Generador de cuadros') (T 'Qué tecnología inventa los cuadros intermedios.') (New-Choice @(@('fsr', 'FSR'), @('dlss', 'DLSS')) (Juego 'frame_generator' 'fsr') { param($v) SetJuego 'frame_generator' $v })
            Add-Header (T 'Escalado')
            Add-Row (T 'Escalador') (T 'Dibuja más chico y agranda: más fps con poca pérdida.') (New-Choice @(@('fsr', 'FSR'), @('dlss', 'DLSS'), @('off', (T 'Del juego'))) (Juego 'upscaler' 'fsr') { param($v) SetJuego 'upscaler' $v })
            Add-Row (T 'Calidad del escalador') (T 'Menos calidad, menos trabajo para la placa de video.') (New-Choice @(@('native', (T 'Nativa')), @('quality', (T 'Calidad')), @('balanced', (T 'Equilibrado')), @('performance', (T 'Rendimiento')), @('ultra performance', (T 'Ultra rendimiento'))) (Juego 'upscaler_mode' 'quality') { param($v) SetJuego 'upscaler_mode' $v })
            Add-Row (T 'Resolución') (T 'La de salida. Tu monitor es 1920×1080.') (New-Choice @(@('1280x720', '1280×720'), @('1600x900', '1600×900'), @('1920x1080', '1920×1080'), @('2560x1440', '2560×1440'), @('3840x2160', '3840×2160')) (Juego 'resolution' '1920x1080') { param($v) SetJuego 'resolution' $v })
            Add-Row (T 'Ventana sin bordes') (T 'Pantalla completa sin cambiar el modo del monitor.') (New-Choice @(@('on', (T 'Sí')), @('off', 'No')) (Juego 'borderless' 'on') { param($v) SetJuego 'borderless' $v })
            Add-Header (T 'Detalle')
            Add-Row (T 'Iluminación global') (T 'En baja parpadean manchas oscuras de luz.') (New-Choice @(@('low', (T 'Baja')), @('medium', (T 'Media')), @('high', (T 'Alta')), @('ultra', 'Ultra')) (Juego 'global_illumination_quality' 'medium') { param($v) SetJuego 'global_illumination_quality' $v 'untested' })
            Add-Row (T 'Texturas') (T 'Completas se ven como en la consola pero usan más memoria de video.') (New-Choice @(@('full', (T 'Completas')), @('1 level down', (T '1 nivel menos')), @('2 levels down', (T '2 niveles menos'))) (Juego 'texture_detail' 'full') { param($v) SetJuego 'texture_detail' $v })
            Add-Row (T 'Todos los ajustes del juego') (T 'Sombras, reflejos, agua, pasto y 90 más en Ajustes del juego.') (& { $b = New-Object Windows.Controls.Button; $b.Style = $R['Boton']; $b.Content = (T 'Ver'); $b.Add_Click({ $ui.NavJuego.IsChecked = $true }); $b })
        }
        'Mundo' {
            $ui.PagTitulo.Text = (T 'Mundo'); $script:sub = (T 'Gente, tráfico y clima del mundo. Se aplica al arrancar.')
            $pct = { param($v) if ($v -ge 0.999) { (T 'Como el juego') } else { '{0:0}%' -f ($v * 100) } }
            $toIni = { param($v) if ($v -ge 0.999) { 'default' } else { $v.ToString('0.0#', [Globalization.CultureInfo]::InvariantCulture) } }
            $num = { param($v) if ($v -eq 'default') { 1.0 } else { [double]::Parse($v, [Globalization.CultureInfo]::InvariantCulture) } }
            Add-Header (T 'Calles')
            Add-Row (T 'Gente en la calle') (T 'Menos gente, menos trabajo para el procesador en la ciudad.') (New-Slider (& $num (Opt 'crowd_density')) 0.3 1 0.05 $pct { param($v) SetOpt 'crowd_density' (& $toIni $v) }.GetNewClosure())
            Add-Row (T 'Tráfico') (T 'Autos circulando y estacionados.') (New-Slider (& $num (Opt 'traffic_density')) 0.3 1 0.05 $pct { param($v) SetOpt 'traffic_density' (& $toIni $v) }.GetNewClosure())
            Add-Header (T 'Cielo')
            Add-Row (T 'Clima como en la consola') (T 'Arreglo de MiniXS: clima dinámico y estaciones que avanzan.') (New-Choice @(@('on', (T 'Activado')), @('off', (T 'Apagado'))) (Opt 'weather_fix' 'off') { param($v) SetOpt 'weather_fix' $v })
            Add-Header (T 'Controles')
            Add-Row (T 'Botones que muestra el juego') '' (New-Choice @(@('auto', 'Auto'), @('playstation', 'PlayStation'), @('xbox', 'Xbox'), @('keys', (T 'Teclado'))) (Opt 'prompts' 'auto') { param($v) SetOpt 'prompts' $v })
            Add-Row (T 'Mouse como en Darner') (T 'El mouse mueve la cámara 1:1, sin simular un stick.') (New-Choice @(@('default', (T 'Del juego')), @('on', (T 'Sí')), @('off', 'No')) (Opt 'darner_mouse') { param($v) SetOpt 'darner_mouse' $v })
        }
        'Rend' {
            $ui.PagTitulo.Text = (T 'Rendimiento'); $script:sub = (T 'Memoria de video, procesador y disco. Se aplica al arrancar.')
            Add-Header (T 'Memoria de video')
            Add-Row (T 'Reserva de texturas chica') (T 'Evita que la memoria de video se desborde después de dormir.') (New-Choice @(@('on', (T 'Activada')), @('off', (T 'Apagada'))) (Opt 'lower_pool' 'off') { param($v) SetOpt 'lower_pool' $v })
            Add-Row (T 'Presupuesto de streaming') (T 'MB para texturas del mundo. El del juego en Series S es 3977.') (New-Choice @(@('default', (T 'Del juego')), @('3000', '3000'), @('2500', '2500'), @('2000', '2000')) (Opt 'stream_budget') { param($v) SetOpt 'stream_budget' $v })
            Add-Header (T 'Procesador')
            Add-Row (T 'Hilos de dibujo') (T 'Menos hilos pelean menos por el procesador en los tiroteos.') (New-Choice @(@('5', '5'), @('6', '6'), @('7', '7'), @('default', '8')) (Opt 'record_threads') { param($v) SetOpt 'record_threads' $v })
            Add-Row (T 'Hilos que descomprimen') (T 'Menos deja más procesador al juego mientras carga.') (New-Choice @(@('2', '2'), @('4', '4'), @('6', '6'), @('default', (T 'Todos'))) (Opt 'decode_threads') { param($v) SetOpt 'decode_threads' $v })
            Add-Row (T 'Ritmo parejo de cuadros') (T 'Menos tirones, a veces 1 o 2 fps menos de promedio.') (New-Choice @(@('off', (T 'Apagado')), @('on', (T 'Encendido'))) (Opt 'even_pacing' 'off') { param($v) SetOpt 'even_pacing' $v })
            Add-Row (T 'Núcleos del procesador') (T 'Rápidos: los mejores núcleos. Libre: decide Windows.') (New-Choice @(@('fast', (T 'Rápidos')), @('free', (T 'Libre')), @('title', (T 'Como la consola'))) (Opt 'cpu_cores' 'fast') { param($v) SetOpt 'cpu_cores' $v })
            Add-Header (T 'Disco')
            Add-Row (T 'Lecturas a la vez') (T 'En un disco mecánico, 2 evita que el cabezal salte.') (New-Choice @(@('1', '1'), @('2', '2'), @('4', '4'), @('default', (T 'Sin límite'))) (Opt 'disk_reads') { param($v) SetOpt 'disk_reads' $v })
            Add-Header (T 'Latencia')
            Add-Row 'AMD Anti-Lag 2' (T 'En el juego: lo decidís con F10.') (New-Choice @(@('menu', (T 'En el juego')), @('on', (T 'Encendido')), @('off', (T 'Apagado'))) (Opt 'antilag2' 'menu') { param($v) SetOpt 'antilag2' $v })
        }
        'Larp' {
            $ui.PagTitulo.Text = (T 'Opciones de larp'); $script:sub = (T 'Todas las líneas de options.ini, con su explicación original. Se aplica al arrancar.')
            $ui.BuscarFila.Visibility = 'Visible'
            Add-Header 'options.ini'
            foreach ($o in Get-LarpOptions) {
                $k = $o.Key
                $onSet = { param($v) SetOpt $k $v }.GetNewClosure()
                if ($o.Choices) {
                    $items = @(); foreach ($c in $o.Choices) { $items += , @($c, $c) }
                    $ctl = New-Choice $items $o.Value $onSet
                } else {
                    $ctl = New-Object Windows.Controls.TextBox
                    $ctl.Text = $o.Value; $ctl.Width = 220
                    $ultimo = @{ v = $o.Value }
                    # Vacío no es un valor: launch.ps1 lo rechaza y el juego no abre. Vuelve el que estaba.
                    $ctl.Add_LostFocus({ param($s, $e) $v = $s.Text.Trim(); if (-not $v) { $s.Text = $ultimo.v } elseif ($v -ne $ultimo.v) { $ultimo.v = $v; & $onSet $v } }.GetNewClosure())
                }
                Add-Row $k $o.Help $ctl -Below
            }
        }
        'Juego' {
            $ui.PagTitulo.Text = (T 'Ajustes del juego'); $script:sub = ((T 'Los {0} ajustes que larp le pasa al juego. Del juego deja el valor de la consola.') -f $Juego.Count)
            $ui.BuscarFila.Visibility = 'Visible'
            foreach ($pg in @('picture', 'untested')) {
                Add-Header $(if ($pg -eq 'picture') { (T 'Probados') } else { (T 'Sin probar: algunos pueden no hacer nada') })
                foreach ($s in @($Juego | Where-Object { $_.page -eq $pg })) {
                    $k = $s.key; $sec = $pg
                    $items = @(, @('__unset', (T 'Del juego'))); foreach ($c in $s.choices) { $items += , @($c, $c) }
                    $ctl = New-Choice $items (Juego $k '__unset') { param($v) SetJuego $k $(if ($v -eq '__unset') { $null } else { $v }) $sec }.GetNewClosure()
                    Add-Row $s.label $s.about $ctl -Below -search $k
                }
            }
        }
        'Mods' {
            $ui.PagTitulo.Text = 'Mods'; $script:sub = (T 'larp carga cada .asi y .dll de la carpeta mods al arrancar. Se aplica al arrancar.')
            $ModsDir = Join-Path $Root 'mods'
            if (-not (Test-Path $ModsDir)) { New-Item -ItemType Directory -Force $ModsDir | Out-Null }
            $mkBtn = { param($t, $act) $b = New-Object Windows.Controls.Button; $b.Style = $R['Boton']; $b.Content = $t; $b.Add_Click($act); $b }
            $abrir = { param($url) { Start-Process $url }.GetNewClosure() }

            Add-Header (T 'Instalados')
            $files = @(Get-ChildItem $ModsDir -File | Where-Object { $_.Name -match '\.(asi|dll)(\.off)?$' })
            if ($files.Count -eq 0) {
                Add-Row (T 'Todavía no hay mods') (T 'Bajá uno de la lista de abajo y tocá Instalar desde archivo.') (New-Object Windows.Controls.Border)
            }
            foreach ($f in $files) {
                $path = $f.FullName; $on = -not $f.Name.EndsWith('.off')
                $nombre = $f.Name -replace '\.off$', ''
                $ctl = New-Choice @(@('on', (T 'Activado')), @('off', (T 'Apagado'))) $(if ($on) { 'on' } else { 'off' }) {
                    param($v)
                    $actual = if (Test-Path $path) { $path } elseif (Test-Path ($path + '.off')) { $path + '.off' } else { $path -replace '\.off$', '' }
                    $base = $actual -replace '\.off$', ''
                    if ($v -eq 'off' -and $actual -eq $base) { Rename-Item $actual ($base + '.off') }
                    if ($v -eq 'on' -and $actual -ne $base) { Rename-Item $actual $base }
                    Show-Saved
                }.GetNewClosure()
                Add-Row $nombre ('{0:N0} KB' -f ($f.Length / 1KB)) $ctl
            }
            $inst = & $mkBtn (T 'Instalar desde archivo…') {
                $d = New-Object System.Windows.Forms.OpenFileDialog
                $d.Filter = 'Mods (*.asi;*.dll;*.zip)|*.asi;*.dll;*.zip'; $d.Multiselect = $true
                if ($d.ShowDialog() -ne 'OK') { return }
                foreach ($p in $d.FileNames) {
                    if ($p -like '*.zip') {
                        $tmp = Join-Path $env:TEMP ('donpollo-mod-' + [guid]::NewGuid())
                        Expand-Archive -LiteralPath $p -DestinationPath $tmp -Force
                        Get-ChildItem $tmp -Recurse -File | Where-Object { $_.Extension -in '.asi', '.dll', '.ini', '.json', '.luau', '.lua' } | ForEach-Object {
                            $rel = $_.FullName.Substring($tmp.Length).TrimStart('\')
                            $dst = Join-Path $ModsDir ($rel -replace '^(mods\\)', '')
                            New-Item -ItemType Directory -Force (Split-Path $dst) | Out-Null
                            Copy-Item $_.FullName $dst -Force
                        }
                        Remove-Item $tmp -Recurse -Force
                    } else { Copy-Item $p $ModsDir -Force }
                }
                Show-Page 'Mods'
            }.GetNewClosure()
            Add-Row (T 'Agregar un mod') (T 'Acepta .asi, .dll o un .zip. Revisá que venga del repositorio del autor.') $inst
            Add-Row (T 'Carpeta de mods') $ModsDir (& $mkBtn (T 'Abrir') { Start-Process explorer.exe $ModsDir }.GetNewClosure())
            Add-Row (T 'Apagar todos los mods') (T 'Arranca larp sin cargar ninguno (LARP_NO_MODS=1).') (New-Choice @(@('0', (T 'Cargarlos')), @('1', (T 'No cargar'))) $(if ((Test-Path (Join-Path $ModsDir '.no_mods')) -and ((Get-Content (Join-Path $ModsDir '.no_mods') -Raw).Trim() -eq '1')) { '1' } else { '0' }) { param($v) Set-Content -Path (Join-Path $ModsDir '.no_mods') -Value $v -NoNewline; Show-Saved }.GetNewClosure())

            Add-Header (T 'Probados en larp-amd (PortWatch)')
            # nombre, qué hace, repositorio de GitHub, archivo de la última versión (regex). Sin archivo: se baja a mano o es un programa aparte.
            $cat = @(
                @('VISE', (T 'Extensor de scripts .asi y Luau con menú de trainer. Base de muchos mods.'), 'letilav0/VISE', 'Runner-Bundle-.*windows-x64\.zip$'),
                @('Kerosene', (T 'Menú y trainer del modo historia, sobre ViceHook.'), 'ACDevkit/Kerosene', '-larp\.zip$'),
                @('Menyoo DX12', (T 'Trainer con overlay y coop P2P. Pesa unos 86 MB.'), 'joeplenty/menyoo-dx12', 'Menyoo-DX12-.*Windows-x64\.zip$'),
                @('Grand Theft Menu', (T 'Menú del modo historia con ajustes de fps y 120 Hz.'), 'APOTHEKKER/GrandTheftMenu', '_PC-XBOX\.zip$'),
                @('Audacity 6 Modloader', (T 'Cargador de paquetes de mods con recarga en caliente.'), 'Audacity6L/Audacity-6-Modloader', '^a6modloader\.dll$'),
                @((T 'Cambio de protagonista'), (T 'Reemplaza a Lucia o Jason por otro personaje, menú con F5.'), 'Sweet-Victory/protagonist-swap-mod', '\.zip$'),
                @('Deezer Radio', (T 'Deezer como estación en la rueda de radios.'), 'Johan0o0/GTA-VI-Deezer-Radio', '^vi_radio\.asi$'),
                @('Meritline', (T 'Logros en pantalla, con soporte de joystick.'), 'iamdopamine/Meritline', '^Achievements\.dll$'),
                @('Mandy-love', (T 'Cambia a Lucia por Mandy en todo el juego. No publica versiones: se baja a mano.'), 'Cosatal/Mandy-love', ''),
                @('AmericasM', (T 'Multijugador con servidor propio. Es un programa aparte.'), 'Vonsek/AmericasM', ''),
                @('GTA 6 Save to Anything', (T 'Pasa partidas entre consolas y emuladores. Programa aparte.'), 'Noamb15/gta6-save-to-anything', '')
            )
            foreach ($m in $cat) {
                if ($m[3]) {
                    $b = New-Object Windows.Controls.Button; $b.Style = $R['Boton']; $b.Content = (T 'Instalar')
                    $repo = $m[2]; $pat = $m[3]; $nom = $m[0]
                    $b.Add_Click({ param($s, $e) Install-Mod $repo $pat $nom $s $ModsDir }.GetNewClosure())
                    Add-Row $m[0] $m[1] $b
                } else { Add-Row $m[0] $m[1] (& $mkBtn (T 'Ver página') (& $abrir ('https://github.com/' + $m[2]))) }
            }

            Add-Header (T 'Hechos por nosotros')
            $Saves = Join-Path $Root 'data\7952987A\saves'
            $Copias = Join-Path $Root 'data\copias-partidas'
            $resCopia = New-Text '' 12 $R['TintaSuave']
            $copiar = & $mkBtn (T 'Hacer copia') {
                New-Item -ItemType Directory -Force $Copias | Out-Null
                $dst = Join-Path $Copias (Get-Date -Format 'yyyy-MM-dd_HH-mm-ss')
                try { Copy-Item -LiteralPath $Saves $dst -Recurse -Force -ErrorAction Stop; $resCopia.Text = (T 'Copia guardada en ') + $dst }
                catch { $resCopia.Text = (T 'No se pudo hacer la copia: ') + $_.Exception.Message }
            }.GetNewClosure()
            $sp = New-Object Windows.Controls.StackPanel; $sp.Orientation = 'Horizontal'
            [void]$sp.Children.Add($copiar)
            $verC = & $mkBtn (T 'Ver copias') { New-Item -ItemType Directory -Force $Copias | Out-Null; Start-Process explorer.exe $Copias }.GetNewClosure(); $verC.Margin = '8,0,0,0'
            [void]$sp.Children.Add($verC)
            $box = New-Object Windows.Controls.StackPanel; [void]$box.Children.Add($sp); $resCopia.Margin = '0,8,0,0'; [void]$box.Children.Add($resCopia)
            Add-Row (T 'Copia de partidas') (T 'Idea de Save to Anything: guarda tus partidas antes de probar un mod. Para volver, copiá una copia sobre saves.') $box -Below

            $diag = Get-Diagnostico
            Add-Row (T 'Último cierre del juego') $diag.Cierre (New-Object Windows.Controls.Border)
            Add-Row (T 'Memoria de video en la última partida') $diag.Memoria (New-Object Windows.Controls.Border)
            Add-Row (T 'Disco en la última partida') $diag.Disco (New-Object Windows.Controls.Border)
            Add-Row (T 'Memoria de video de otros programas') (Get-VramOtros) (New-Object Windows.Controls.Border)
        }
        'Config' {
            $ui.PagTitulo.Text = (T 'Configuración'); $script:sub = (T 'Dónde está el juego y cómo arranca.')
            Add-Header (T 'Juego')
            $dir = Get-GameDir
            $sp = New-Object Windows.Controls.StackPanel
            $line = New-Object Windows.Controls.StackPanel; $line.Orientation = 'Horizontal'
            $tb = New-Object Windows.Controls.TextBox; $tb.Width = 440; $tb.Text = $dir
            $btn = New-Object Windows.Controls.Button; $btn.Style = $R['Boton']; $btn.Content = (T 'Elegir…'); $btn.Margin = '8,0,0,0'
            [void]$line.Children.Add($tb); [void]$line.Children.Add($btn)
            $ok = $dir -and (Test-Path (Join-Path $dir 'game_scarlett_master.exe'))
            $st = New-Text $(if ($ok) { (T 'Encontré el juego en esa carpeta.') } else { (T 'No encuentro game_scarlett_master.exe en esa carpeta.') }) 12 $(if ($ok) { $R['TintaSuave'] } else { $R['Acento'] })
            $st.Margin = '0,8,0,0'
            [void]$sp.Children.Add($line); [void]$sp.Children.Add($st)
            $apply = {
                param($path)
                $path = "$path".Trim()
                if ($path -and (Test-Path (Join-Path $path 'game_scarlett_master.exe'))) {
                    Write-Text $GameDirFile @{ Text = $path; Bom = $true }
                    $st.Text = (T 'Guardado. Encontré el juego en esa carpeta.'); $st.Foreground = $R['TintaSuave']; Show-Saved
                } else { $st.Text = (T 'No encuentro game_scarlett_master.exe ahí. Elegí la carpeta del juego.'); $st.Foreground = $R['Acento'] }
            }.GetNewClosure()
            $btn.Add_Click({
                $d = New-Object System.Windows.Forms.FolderBrowserDialog
                $d.Description = (T 'Carpeta del juego (la que tiene game_scarlett_master.exe)')
                if ($tb.Text -and (Test-Path $tb.Text)) { $d.SelectedPath = $tb.Text }
                if ($d.ShowDialog() -eq 'OK') { $tb.Text = $d.SelectedPath; & $apply $d.SelectedPath }
            }.GetNewClosure())
            $tb.Add_LostFocus({ param($s, $e) & $apply $s.Text }.GetNewClosure())
            Add-Row (T 'Carpeta del juego') (T 'El volcado de Xbox de GTA VI.') $sp -Below
            Add-Row (T 'Consola') (T 'Series S pide menos a la PC; Series X tiene más detalle y memoria.') (New-Choice @(@('s', 'Series S'), @('x', 'Series X')) (Get-Consola) { param($v) Set-Content -Path $ConsoleFile -Value $v -NoNewline; Update-Estado; Show-Saved })
            Add-Row (T 'Idioma del juego') (T 'Texto y subtítulos del juego. Auto usa el idioma de Windows. Se aplica al arrancar.') (New-Choice @(@('en-us', 'English'), @('es-mx', (T 'Español (Latinoamérica)')), @('es-es', (T 'Español (España)')), @('auto', 'Auto')) (Opt 'game_language' 'en-us') { param($v) SetOpt 'game_language' $v })
            Add-Header (T 'Carpetas')
            $mk = { param($t, $p) $b = New-Object Windows.Controls.Button; $b.Style = $R['Boton']; $b.Content = $t; $b.Add_Click({ if (-not (Test-Path $p)) { New-Item -ItemType Directory -Force $p | Out-Null }; Start-Process explorer.exe $p }.GetNewClosure()); $b }
            Add-Row (T 'Fondos del launcher') (T 'Poné fotos .jpg o .png acá y se alternan en el inicio.') (& $mk (T 'Abrir') $Fondos)
            Add-Row (T 'Registros') (T 'play.log y play.prev.log de cada partida.') (& $mk (T 'Abrir') (Join-Path $Root 'logs'))
            Add-Row (T 'Datos del juego') (T 'Partidas guardadas y settings.ini.') (& $mk (T 'Abrir') (Join-Path $Root 'data\7952987A'))
            # Importar caché de shaders y pipelines de otra carpeta de Larp-Donpollo.
            $cbtn = New-Object Windows.Controls.Button; $cbtn.Style = $R['Boton']; $cbtn.Content = (T 'Importar…')
            $cst = New-Text '' 12 $R['TintaTenue']; $cst.TextWrapping = 'Wrap'; $cst.Margin = '0,6,0,0'
            $csp = New-Object Windows.Controls.StackPanel; [void]$csp.Children.Add($cbtn); [void]$csp.Children.Add($cst)
            $cbtn.Add_Click({
                $d = New-Object System.Windows.Forms.FolderBrowserDialog
                $d.Description = (T 'Carpeta de otra instalación de Larp-Donpollo (la que tiene Larp-Donpollo.cmd)')
                if ($d.ShowDialog() -ne 'OK') { return }
                $src = $d.SelectedPath
                if ((Resolve-Path $src).Path.TrimEnd('\') -eq (Resolve-Path $Root).Path.TrimEnd('\')) { $cst.Text = (T 'Esa es esta misma carpeta.'); $cst.Foreground = $R['Acento']; return }
                $sc = Join-Path $src 'cache'
                if (-not ((Test-Path (Join-Path $sc 'shaders')) -or (Test-Path (Join-Path $sc 'pipelines')))) { $cst.Text = (T 'No encuentro cache\shaders ni cache\pipelines ahí. Elegí la carpeta de otra instalación de Larp-Donpollo.'); $cst.Foreground = $R['Acento']; return }
                $exeOtra = Join-Path $src 'bin\larp.exe'
                $vOtra = if (Test-Path $exeOtra) { try { "$(& $exeOtra --version 2>$null)".Trim() } catch { '' } } else { '' }
                $vEsta = "$($ui.Version.Text)".Trim()
                if (-not $vOtra -or $vOtra -ne $vEsta) {
                    $r = [System.Windows.MessageBox]::Show(((T 'Esa carpeta es de otra versión de larp:\n\n  Esa: {0}\n  Esta: {1}\n\nSi la traducción de shaders cambió entre versiones, casi nada del caché va a servir y larp lo vuelve a armar igual. No rompe nada: larp revisa cada shader antes de usarlo.\n\n¿Copiar igual?') -f $(if ($vOtra) { $vOtra } else { (T 'desconocida') }), $vEsta), (T 'Importar caché'), 'YesNo', 'Question')
                    if ($r -ne 'Yes') { $cst.Text = (T 'No se copió nada.'); $cst.Foreground = $R['TintaTenue']; return }
                }
                $cbtn.IsEnabled = $false; $cst.Foreground = $R['TintaSuave']; $cst.Text = (T 'Copiando el caché… puede tardar unos minutos.')
                $procs = foreach ($sub in 'shaders', 'pipelines') {
                    if (Test-Path (Join-Path $sc $sub)) {
                        Start-Process robocopy -ArgumentList @("`"$(Join-Path $sc $sub)`"", "`"$(Join-Path $Root "cache\$sub")`"", '/E', '/XO', '/R:1', '/W:1', '/NP', '/NFL', '/NDL', '/MT:4') -WindowStyle Hidden -PassThru
                    }
                }
                $t = New-Object Windows.Threading.DispatcherTimer; $t.Interval = [TimeSpan]::FromSeconds(1)
                $t.Add_Tick({
                    if (@($procs | Where-Object { -not $_.HasExited }).Count) { return }
                    $t.Stop(); $cbtn.IsEnabled = $true
                    $mal = @($procs | Where-Object { $_.ExitCode -ge 8 }).Count
                    if ($mal) { $cst.Text = (T 'Algo no se pudo copiar (¿disco lleno o archivos en uso?). Lo que se copió sirve igual.'); $cst.Foreground = $R['Acento'] }
                    else { $cst.Text = (T 'Listo. El próximo arranque usa lo que sirva de ese caché.'); $cst.Foreground = $R['TintaSuave']; Show-Saved }
                }.GetNewClosure())
                $t.Start()
            }.GetNewClosure())
            Add-Header (T 'Caché')
            Add-Row (T 'Importar caché de otra versión') (T 'Copia los shaders y pipelines ya armados de otra carpeta de Larp-Donpollo, para no esperar la primera carga. Sirve sobre todo entre versiones que no cambian la traducción de shaders.') $csp -Below
            Add-Header 'Idioma / Language'
            Add-Row (T 'Idioma') (T 'Idioma del launcher. Se reabre para aplicarlo.') (New-Choice @(@('en', 'English'), @('es', 'Español')) $Idioma {
                param($v)
                if ($v -eq $Idioma) { return }
                Set-Content -Path $IdiomaFile -Value $v -NoNewline
                $env:DONPOLLO_PAGE = 'NavConfig'; $env:DONPOLLO_SIN_AVISO = '1'
                Start-Process powershell -ArgumentList @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-STA', '-WindowStyle', 'Hidden', '-File', "`"$PSCommandPath`"") -WorkingDirectory $Root
                Close-Suave
            })
            Add-Header (T 'Acerca de')
            Add-Row (T 'Versión de larp') $ui.Version.Text (New-Object Windows.Controls.Border)
        }
    }
    $ui.PagSub.Text = $script:sub
    $ui.Scroll.ScrollToTop()
}

$ui.Buscar.Add_TextChanged({
    $q = $ui.Buscar.Text.Trim().ToLower()
    foreach ($el in $ui.Filas.Children) {
        if ($el -is [Windows.Controls.Border]) {
            foreach ($c in $el.Child.Children) {
                if ($c -is [Windows.Controls.Grid]) { $c.Visibility = $(if (-not $q -or $c.Tag.Contains($q)) { 'Visible' } else { 'Collapsed' }) }
                else { $c.Visibility = $(if ($q) { 'Collapsed' } else { 'Visible' }) }
            }
        }
    }
})

$navMap = [ordered]@{ NavInicio = 'Inicio'; NavImagen = 'Imagen'; NavMundo = 'Mundo'; NavRend = 'Rend'; NavLarp = 'Larp'; NavJuego = 'Juego'; NavMods = 'Mods'; NavConfig = 'Config' }
foreach ($k in $navMap.Keys) {
    $page = $navMap[$k]
    $ui[$k].Add_Checked({
        if ($page -eq 'Inicio') {
            $ui.PagAjustes.Visibility = 'Collapsed'; $ui.PagInicio.Visibility = 'Visible'
            Start-Anim $ui.PagInicio $OP 1 260 0 $EaseOut 0
            Update-Estado
        } else {
            Show-Page $page
            $ui.PagInicio.Visibility = 'Collapsed'; $ui.PagAjustes.Visibility = 'Visible'
            Start-Anim $ui.PagAjustes $OP 1 220 0 $EaseOut 0
            Start-Anim $ui.AjustesX $TX 0 280 0 $EaseOut 16
        }
    }.GetNewClosure())
}

function Update-Estado {
    $f = Opt 'frame_rate'
    $f = if ($f -eq 'default') { (T 'fps del juego') } else { "$f fps" }
    $g = if ((Juego 'frame_generation' 'off') -ne 'off') { (T ' con frame generation 2x') } else { '' }
    $q = @{ native = (T 'Nativa'); quality = (T 'Calidad'); balanced = (T 'Equilibrado'); performance = (T 'Rendimiento'); 'ultra performance' = (T 'Ultra rendimiento') }[(Juego 'upscaler_mode' 'quality')]
    $res = (Juego 'resolution' '1920x1080') -replace 'x', '×'
    $ui.Estado.Text = "$f$g  ·  FSR $q  ·  $res"
    $cons = (Get-Consola).ToUpper()
    $ui.Sobre.Text = "LARP-DONPOLLO  ·  XBOX SERIES $cons"
    $ui.ConsolaChip.Text = "Xbox Series $cons"
    $script:cmd = if ($cons -eq 'X') { 'series-x.cmd' } else { 'series-s.cmd' }
}
$ui.Version.Text = try { "$(& (Join-Path $PSScriptRoot 'larp.exe') --version 2>$null)" -replace '^larp ', 'Larp-Donpollo ' } catch { 'Larp-Donpollo' }
Update-Estado
$s = Get-LastSession
$ui.Sesion.Text = if (-not $s) { (T 'Todavía no hay partidas registradas.') }
    elseif ($s.Crash) { (T 'La última partida terminó con un crash  ·  ') + $s.When.ToString('dd/MM HH:mm') }
    elseif ($s.Median) { (T 'Última partida: {0:0.#} fps de mediana, {1:0.#} en los peores momentos  ·  {2} min  ·  {3}') -f $s.Median, $s.Low, $s.Minutes, $s.When.ToString('dd/MM HH:mm') }
    else { (T 'Última partida: ') + $s.When.ToString('dd/MM HH:mm') }

$win.Add_ContentRendered({
    Start-Anim $ui.Marco $OP 1 420
    Start-Anim $ui.MarcoEscala $SX 1 520; Start-Anim $ui.MarcoEscala $SY 1 520
    Start-Anim $ui.Barra $OP 1 500 150
    Start-Anim $ui.Barra.RenderTransform $TX 0 600 150
    $i = 0
    foreach ($n in 'Sobre', 'Titulo', 'Estado', 'FilaJugar') {
        $d = 240 + 70 * $i++
        Start-Anim $ui[$n] $OP 1 600 $d
        Start-Anim $ui[$n].RenderTransform $TY 0 700 $d
    }
    Start-Anim $ui.Sesion $OP 1 600 560
    Start-Anim $ui.Horizonte $OP 0.7 900 400
    Start-Anim $ui.HorizonteEscala $SX 1 1400 400
    Start-Anim $ui.Halo $OP 0.75 2600 1200 $EaseInOut -Forever
    Start-Anim $ui.SolY $TY 18 9000 0 $EaseInOut -Forever
})

$ui.BtnJugar.Add_MouseEnter({ Start-Anim $ui.JugarEscala $SX 1.03 200; Start-Anim $ui.JugarEscala $SY 1.03 200 })
$ui.BtnJugar.Add_MouseLeave({ Start-Anim $ui.JugarEscala $SX 1 200; Start-Anim $ui.JugarEscala $SY 1 200 })
$ui.BtnJugar.Add_PreviewMouseLeftButtonDown({ Start-Anim $ui.JugarEscala $SX 0.97 110; Start-Anim $ui.JugarEscala $SY 0.97 110 })

$fotos = @(Get-ChildItem $Fondos -File -ErrorAction SilentlyContinue | Where-Object { $_.Extension -match '^\.(jpe?g|png|bmp)$' } | Sort-Object { Get-Random })
$script:fi = 0; $script:capa = $ui.FotoA
function Show-Foto {
    if ($fotos.Count -eq 0) { return }
    $img = New-Object Windows.Media.Imaging.BitmapImage
    $img.BeginInit(); $img.CacheOption = 'OnLoad'; $img.DecodePixelWidth = 1920; $img.UriSource = New-Object Uri $fotos[$script:fi % $fotos.Count].FullName; $img.EndInit()
    $script:fi++
    $nueva = $script:capa
    $vieja = if ($nueva -eq $ui.FotoA) { $ui.FotoB } else { $ui.FotoA }
    $nueva.Source = $img
    Start-Anim $nueva $OP 1 1800 0 $EaseInOut
    Start-Anim $vieja $OP 0 1800 0 $EaseInOut
    Start-Anim $nueva.RenderTransform $SX 1.08 14000 0 $EaseInOut 1.0
    Start-Anim $nueva.RenderTransform $SY 1.08 14000 0 $EaseInOut 1.0
    $script:capa = $vieja
}
if ($fotos.Count -gt 0) {
    $ui.Sol.Visibility = 'Collapsed'
    Show-Foto
    if ($fotos.Count -gt 1) {
        $t = New-Object Windows.Threading.DispatcherTimer
        $t.Interval = [TimeSpan]::FromSeconds(12)
        $t.Add_Tick({ Show-Foto })
        $t.Start()
    }
}

$ui.Arrastre.Add_MouseLeftButtonDown({ $win.DragMove() })
$ui.BtnMin.Add_Click({ $win.WindowState = 'Minimized' })
# Cierre suave y parejo (la X y Jugar): se apaga la ventana entera y se achica apenas hacia adentro.
# Antes se agrandaba el marco por encima de la ventana transparente y se veía cortado y a los saltos.
$script:cerrando = $false
function Close-Suave([int]$delay = 0) {
    if ($script:cerrando) { return }; $script:cerrando = $true
    $ui.Marco.BeginAnimation($OP, $null); $ui.MarcoEscala.BeginAnimation($SX, $null); $ui.MarcoEscala.BeginAnimation($SY, $null)
    Start-Anim $win $OP 0 240 $delay
    Start-Anim $ui.MarcoEscala $SX 0.985 240 $delay; Start-Anim $ui.MarcoEscala $SY 0.985 240 $delay
    $c = New-Object Windows.Threading.DispatcherTimer
    $c.Interval = [TimeSpan]::FromMilliseconds($delay + 260)
    $c.Add_Tick({ $c.Stop(); $win.Close() }.GetNewClosure())
    $c.Start()
}
$ui.BtnCerrar.Add_Click({ Close-Suave })
$win.Add_KeyDown({ param($s, $e) if ($e.Key -eq 'Escape' -and -not $ui.NavInicio.IsChecked) { $ui.NavInicio.IsChecked = $true } })

$ui.BtnJugar.Add_Click({
    $dir = Get-GameDir
    if (-not $dir -or -not (Test-Path (Join-Path $dir 'game_scarlett_master.exe'))) {
        $ui.NavConfig.IsChecked = $true
        $ui.PagSub.Text = (T 'Falta elegir la carpeta del juego para poder jugar.')
        return
    }
    Use-AutoPreset
    Update-HddMode
    Update-Estado
    $ui.BtnJugar.Content = (T 'Arrancando…')
    $ui.BtnJugar.IsEnabled = $false
    # -Intro: sin él, launch.ps1 le pasa -skipToIIS al juego y la intro de Rockstar no se ve (pantalla negra).
    Start-Process -FilePath (Join-Path $Root $script:cmd) -ArgumentList '-Intro' -WorkingDirectory $Root
    # Deja ver "Arrancando…" un instante y después se apaga igual que con la X.
    Close-Suave 450
})

# ---- Aviso de versión nueva: una sola vez por versión. Sí abre la página; No, no se vuelve a preguntar por esa versión. ----
$VersionFile = Join-Path $PSScriptRoot 'version.txt'
$AvisoFile = Join-Path $Root 'aviso-version.txt'
function ConvertTo-Ver([string]$t) { $t = $t.Trim().TrimStart('vV'); try { [version]($t -replace '[^0-9.].*$', '') } catch { $null } }
$win.Add_ContentRendered({
    if ($env:DONPOLLO_SIN_AVISO) { return }
    $actual = if (Test-Path $VersionFile) { ConvertTo-Ver (Get-Content $VersionFile -Raw) } else { $null }
    if (-not $actual) { return }
    # La consulta va en otro hilo y arranca 2 s después de abrir: crear ese hilo traba
    # la ventana un instante y se comía la animación de entrada.
    $espera = New-Object Windows.Threading.DispatcherTimer; $espera.Interval = [TimeSpan]::FromSeconds(2)
    $espera.Add_Tick({ $espera.Stop(); & $global:DonpolloBuscarVersion }.GetNewClosure())
    $espera.Start()
}.GetNewClosure())
# Global: los manejadores con GetNewClosure tienen su propio $script: y no lo veían (el aviso nunca salía).
$global:DonpolloBuscarVersion = {
    $actual = if (Test-Path $VersionFile) { ConvertTo-Ver (Get-Content $VersionFile -Raw) } else { $null }
    if (-not $actual) { return }
    $ps = [PowerShell]::Create()
    [void]$ps.AddScript({
        [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
        $wc = New-Object Net.WebClient
        $wc.Headers.Add('User-Agent', 'Larp-Donpollo-Launcher')
        $wc.Headers.Add('Accept', 'application/vnd.github+json')
        $wc.DownloadString('https://api.github.com/repos/donpolloasd/larp-donpollo/releases/latest')
    })
    $job = $ps.BeginInvoke()
    $t = New-Object Windows.Threading.DispatcherTimer; $t.Interval = [TimeSpan]::FromMilliseconds(500)
    $t.Add_Tick({
        $script:avisoTicks++
        if (-not $job.IsCompleted) { if ($script:avisoTicks -gt 30) { $t.Stop(); $ps.Dispose() }; return }
        $t.Stop()
        try { $texto = "$($ps.EndInvoke($job))"; $ps.Dispose(); $rel = $texto | ConvertFrom-Json } catch { return }
        $nueva = ConvertTo-Ver "$($rel.tag_name)"
        if (-not $nueva -or $nueva -le $actual) { return }
        $visto = if (Test-Path $AvisoFile) { (Get-Content $AvisoFile -Raw).Trim() } else { '' }
        if ($visto -eq "$($rel.tag_name)") { return }
        Set-Content -Path $AvisoFile -Value "$($rel.tag_name)" -NoNewline
        $r = [System.Windows.MessageBox]::Show($win, ((T 'Salió Larp-Donpollo {0} (tenés {1}).\n\n¿Querés abrir la página para bajarla?\n\nSi decís que no, no te vuelvo a avisar de esta versión.') -f $rel.tag_name, $actual), (T 'Versión nueva'), 'YesNo', 'Information')
        if ($r -eq 'Yes' -and "$($rel.html_url)" -like 'https://github.com/donpolloasd/larp-donpollo/*') { Start-Process "$($rel.html_url)" }
    }.GetNewClosure())
    $t.Start()
}

if ($env:DONPOLLO_PAGE) { $win.Add_ContentRendered({ $ui[$env:DONPOLLO_PAGE].IsChecked = $true }) }
[void]$win.ShowDialog()
