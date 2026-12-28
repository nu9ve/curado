<p align="center"><img src="docs/assets/logo.svg" width="72" height="72" alt="curado"></p>
<h1 align="center">curado</h1>
<p align="center">Tu música. Dos decks. Espacio para jugar.<br>Un reproductor y mezclador de escritorio que se toca con el teclado.</p>
<p align="center"><a href="README.md">English</a> · <a href="docs/SETUP.md">Instalar con tu agente</a> · <a href="docs/README.md">Documentación</a> · Hecho por <a href="https://nu9ve.xyz">nu9ve</a></p>

Bienvenido. **curado** es un espacio para escuchar tu colección, probar una transición o tocar un set completo desde el teclado. Es una biblioteca de música y una consola de dos decks con la disposición de un sistema DJ todo en uno, con su propio motor de audio. Tu música se queda donde está: curado nunca mueve ni edita tus archivos.

![La consola de curado con dos decks cargados, un auto loop activo y etiquetas de teclado en cada control](docs/assets/console.jpg)

_La consola con pistas inventadas. Cada etiqueta clara es la tecla de ese control._

## Qué trae

**Una consola para tocar.** Platos para hacer scratch, hot cues, slip, reversa, beat jump y pads de cues, loops, rolls, samples, cambios de tono y Release FX. Guarda hot cues que hacen loop, mantén un **TRIGGER FX** que sigue tu presión y presiona **AUTO LOOP** para hacer un loop sin marcar IN ni OUT, y elige su duración de 1/4 a 32 beats, incluso mientras suena.

**Efectos en cada canal.** Seis efectos de color y dieciséis de beat, incluidos Stutter y Recycler, distintos por canal y en el master.

**El teclado y tus manos a la vez.** Cada control muestra su tecla. Sigue tocando desde el teclado mientras arrastras un fader o giras un knob, reasigna lo que quieras o conecta un controlador MIDI: uno que curado conoce se configura solo, y cualquier otro se explora y se aprende control por control ([MIDI](docs/MIDI.md)). Mantén Option para llegar a todo el mixer con flechas. En un trackpad con Force Touch, los controles dan toques al moverse y, si presionas más fuerte, se mueven más fino.

**Tu USB de rekordbox tal como está.** Playlists, covers, grids, tonalidades y hot cues aparecen al conectarlo. curado solo lo lee, y puede devolver tus cues con un `rekordbox.xml`.

|                                                                                                         |                                                                                          |
| ------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| ![Consola y biblioteca lado a lado, con covers en la lista de pistas](docs/assets/mix-library.jpg)      | ![Reproductor con cover, waveform, visual reactivo y biblioteca](docs/assets/player.jpg) |
| **Mezcla:** una sola pantalla fija, con biblioteca, herramientas y mapa de teclado en un panel lateral. | **Reproductor:** un deck, una cola con repetición y un visual que sigue la música.       |
| ![La consola con estilo gótico y acento violeta](docs/assets/console-gothic.jpg)                        | ![Ajustes de apariencia con estilos, temas y colores](docs/assets/settings.jpg)          |
| **Tu color en cada estilo:** curado, pixel, gothic, y2k y minimal.                                      | **Configuración:** apariencia, salida de audio, teclado y MIDI.                          |

_Muestran la interfaz real en un navegador, con pistas inventadas y un sustituto del motor de audio. [Cómo se hacen](docs/README.md#pictures)._

<details>
<summary>El paisaje sonoro Metal</summary>

![Paisaje sonoro Metal de curado](docs/assets/visual-metal.jpg)

_Una ventana aparte en macOS con siete escenas, como la ciudad espectral y el osciloscopio circular. Esta imagen muestra una escena anterior de terreno._

</details>

## Todo lo que hace

- **Escuchar:** busca en tu biblioteca, ordénala por cualquier columna, guarda favoritos y playlists, usa una cola con repetición o cambia a una vista mini siempre encima. Los covers vienen de rekordbox o del archivo; si no hay, se ve un patrón con dither.
- **Mezclar:** dos decks con vistas RX3, DDJ-SB, curado, Compacta y Monitor, ocho hot cues por pista, loops por beats, sync de tempo y fase, EQ de tres bandas, filtros, trim, curvas de crossfader y ocho samples.
- **Colecciona:** pistas, loops y stems en una sola biblioteca, con etiquetas, búsquedas guardadas y una selección rápida para los pads, con bancos. Guarda un loop sin copiar audio, marca cualquier cosa como sample y separa pistas en stems con Demucs, de forma opcional, bajo un límite de espacio que tú eliges.
- **Sin perder nada:** los archivos se reconocen cuando se mueven o cuando vuelve un disco, y el mismo contenido no se lista dos veces.
- **Iguala tonalidades de un vistazo:** la tonalidad de cada deck en color en la pantalla, con los semitonos hasta el otro, a una pulsación.
- **Preparar:** BPM, grid, compases y tonalidad estimados sobre toda la pista, en notación americana y Camelot. Corrígelos a mano. Key lock y transposición de ±12 semitonos. Las pistas cuyo tempo se mueve pueden seguir sus propios beats.
- **Audífonos:** con una salida de cuatro canales o más, el 3 y el 4 se vuelven un bus de cue con mezcla y nivel, más Touch Preview de la pista seleccionada.
- **Superficies extra:** dos pads XY con ocho modos, con el dedo, el puntero o, si quieres, por cámara, que está apagada hasta que la pidas y se queda en tu Mac. Cada mano mueve su lado, la cercanía es un tercer eje, y manos y cara juntas dan tres efectos.
- **Trae tu disco:** los discos conectados aparecen en la barra lateral. Un USB de rekordbox muestra sus playlists; en cualquier otro puedes buscar audio.
- **Personalizar:** cinco estilos, tu propio color, temas claro/oscuro/sistema y opciones de waveform.
- **Visualizar:** un visual reactivo en el reproductor y, en macOS, una ventana Metal con siete escenas. Ajusta brillo, reactividad, velocidad y color, arrastra la cámara, H oculta controles y F es pantalla completa.
- **Explorar:** radio fractos y SoundCloud dentro de la app. Su audio web va aparte del mixer nativo.

Tu biblioteca y mezcla local funcionan sin internet. Los servicios web sí necesitan conexión. No hay WebAudio que sustituya al motor nativo.

La interfaz comienza en español; el inglés está en Configuración y aún tiene algunos mensajes nativos en español. BPM, tonalidad y grid son estimaciones que puedes corregir.

> **0.2.0 · en desarrollo.** Compilación y pruebas automatizadas en Apple Silicon, y en Windows 11 x64 con [su propio instalador](docs/INSTALLER.md) generado. Faltan escucharla y probar hardware en Windows, validación de hardware en Linux y la firma para Windows. Revisa el [estado](docs/STATUS.md) y [lo que conviene saber](#antes-de-empezar).

## Descargar

[Descarga la última versión de curado](https://github.com/nu9ve/curado/releases/latest) para Mac con Apple Silicon y macOS 12 o posterior, firmada y notarizada por Apple. Abre el `.dmg` y arrastra curado al disco.

[Descarga curado para Windows](https://github.com/nu9ve/curado/releases/tag/v0.2.0.7), para Windows 11 de 64 bits. Todavía no tiene una firma pública: Windows avisa (**Más información → Ejecutar de todas formas**) y, la primera vez, el instalador pide confiar en el certificado de nu9ve, con permiso de administrador. La página de la descarga explica cada paso y cómo contarnos qué pasó.

Aún no hay descarga para Mac con Intel ni para Linux: ahí se compila desde el código.

## Dáselo a tu agente

Abre el repo en tu agente de programación y pega esto:

```text
Ayúdame a instalar curado en este equipo. Lee primero AGENTS.md y docs/SETUP.md.
Revisa mi sistema operativo y requisitos, instala desde los lockfiles y ejecuta
las comprobaciones indicadas. En macOS, compila e instala con bun run desktop:install.
No abras la app ni interrumpas una sesión de audio existente. Dime qué pasó las
pruebas y qué queda pendiente de verificar manualmente.
```

La [guía de instalación](docs/SETUP.md) reúne requisitos, diferencias entre sistemas, actualizaciones y problemas habituales. [AGENTS.md](AGENTS.md) explica los contratos que debe conservar cualquier cambio. No necesitas entender el motor de audio para probar la app.

## Instalar por tu cuenta

Para compilar curado desde el código necesitas Bun, Rust estable y los [requisitos de tu plataforma](docs/PLATFORMS.md). En Mac: Xcode completo, herramientas de línea de comandos, C++ y libclang.

```sh
git clone https://github.com/nu9ve/curado.git
cd curado
bun install --frozen-lockfile
bun run desktop:install
```

`desktop:install` es **solo para macOS**. Deja `~/Applications/curado.app`, verifica la firma local y la registra para Spotlight/Raycast. No la abre ni cierra una instancia existente. Sal de curado antes de actualizar; el índice del launcher puede tardar. Firma con tu identidad Apple Development (ad hoc si no hay ninguna), no es una notarización para distribución.

Para desarrollo: `bun run desktop`. `bun run dev` solo muestra la interfaz en el navegador, sin audio nativo. En **Windows**, sigue [curado en Windows](docs/WINDOWS.md) (en inglés): requisitos con winget, `bun run windows:release` para [el instalador propio de curado](docs/INSTALLER.md) (un solo archivo, por usuario, y nunca cierra un curado que está sonando), qué es solo de macOS y cómo depurar. Linux tiene sus requisitos en [Plataformas](docs/PLATFORMS.md) y aún necesita validación física.

Después de cambiar código, `bun run desktop:install` recompila y actualiza tu Mac. `--no-build` solo reutiliza un bundle que acabas de compilar y verificar.

## Tu primera mezcla

1. Abre curado y elige **sesión de prueba** en la barra lateral. Genera dos pistas cortas y cuatro samples locales; no descarga música.
2. Cambia a **Mezcla**, presiona `F` y `J` para reproducir cada deck y mueve el crossfader.
3. Presiona `B` para un auto loop de cuatro beats y `B` otra vez para salir. Señala cualquier control para ver su ayuda en el footer.
4. Importa tu música cuando quieras. Importar registra referencias a los archivos, muestra su avance archivo por archivo y se puede cancelar; retirar una pista nunca borra su original.

Para usar un Pioneer DDJ-SB y un USB de rekordbox en Mac, sigue la [configuración y las pruebas de MIDI y audio](docs/MIDI.md#macos-hardware-check).

Cada mano toca su deck, con el mismo dedo para la misma función:

| Acción         | Deck 1    | Deck 2    | Con Shift   | Con Control  |
| -------------- | --------- | --------- | ----------- | ------------ |
| Play/pausa     | `F`       | `J`       |             |              |
| Cue            | `D`       | `K`       |             |              |
| Sync           | `G`       | `H`       | deck master | key lock     |
| Hot cues A–D   | `1 2 3 4` | `7 8 9 0` | guardar     | borrar       |
| Hot cues E–H   | `Q W E R` | `U I O P` | guardar     | borrar       |
| Auto loop      | `B`       | `N`       | más corto   | más largo    |
| Loop in / out  | `Z` `X`   | `/` `.`   | ½ / 2×      |              |
| Reloop         | `C`       | `,`       | quantize    |              |
| Nudge          | `A` `S`   | `L` `;`   | un beat     | cuatro beats |
| Slip           | `V`       | `M`       | reversa     |              |
| Beat FX on/off | `T`       | `Y`       |             |              |

`Espacio` detiene o inicia toda la mezcla. `↑ ↓` recorre la lista y `Shift + ← →` carga la pista seleccionada en el deck 1 o 2. `Control + ← ↓ →` mueve el crossfader. `Option` con el número de un hot cue dispara un sample. `Option` con la tecla de un control y flechas ajusta el mixer: ↑ arriba, ↓ silencio, ← → centro. `Esc` silencia el audio nativo, no el web. Mantén `Option` al arrastrar una perilla o un fader para afinarlo; con flechas, `Shift` da pasos más grandes. Las teclas siguen funcionando mientras arrastras un control o justo después de tocarlo. Se reasignan en **Configuración → Teclado**. [Controles completos](docs/CONTROLS.md).

## Antes de empezar

- Las pistas se cargan completas en memoria, unos 21 MiB por minuto: hasta unos **90 minutos por pista** y 3 GiB en total. Durante la sesión nada depende del disco.
- Los efectos están medidos. La reproducción y la mezcla se escucharon en el sistema del mantenedor, pero nada se comparó lado a lado con el hardware en el que se inspira.
- El DDJ-SB abrió una salida CoreAudio de cuatro canales y el motor recibió un comando de cue en una prueba silenciosa. Faltan escuchar el master y los audífonos por separado y probar la cámara y la presión del trackpad. Un dispositivo perdido durante una sesión se recupera a mano. Si no hay salida al abrir, el motor arranca en cuanto aparece una.
- Los USB de rekordbox son de solo lectura, y los que solo tienen la base OneLibrary se ven como archivos normales. Los cues llegan a rekordbox con un XML que aún no se ha probado en rekordbox, así que primero respalda su biblioteca. Las pistas del USB sin un original seguro en la computadora llegan allí como otras pistas.
- BPM, grid y tonalidad son estimaciones medidas contra las de rekordbox y pueden fallar: revísalos antes de mezclar. Seguir el tempo es opcional por pista porque se activa en algunas estables. En una pista transpuesta, las notas muy graves pueden quedar algo altas.
- La reproducción y el login web dentro de la app aún necesitan validación real. El audio web no responde al master, los efectos, el sync ni el pánico locales.

Son prioridades activas, no opciones ocultas. Lo que sigue está en [Roadmap](docs/ROADMAP.md). Para contribuir, empieza en [AGENTS.md](AGENTS.md) y el [mapa de documentación](docs/README.md). Compilar no demuestra calidad auditiva ni estabilidad en directo.

## Licencia y créditos

Hecho por [nu9ve](https://nu9ve.xyz). El código propio de curado se licencia bajo [MIT](LICENSE-MIT) o [Apache-2.0](LICENSE-APACHE), a elección de quien lo use, como el resto del código abierto de nu9ve. Las dependencias, las fuentes y la copia fijada de [nu9ve/core](vendor/nu9ve-core/SOURCE) conservan sus licencias.

Los nombres curado y nu9ve, sus logotipos e íconos son marcas: la licencia cubre el código, no su uso para identificar otro producto. Un fork lleva su propio nombre e ícono. Las obligaciones de las dependencias y lo que falta para una release pública están en [Licensing](docs/LICENSING.md).
