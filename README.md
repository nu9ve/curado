<p align="center">
  <img src="docs/assets/logo.svg" width="72" height="72" alt="curado">
</p>
<h1 align="center">curado</h1>
<p align="center">Your music. Two decks. Room to play.<br>A desktop music player and mixer, made for your keyboard.</p>
<p align="center"><a href="README.es.md">Español</a> · <a href="https://github.com/nu9ve/curado/releases/tag/v0.3.0">Download for Mac</a> · <a href="https://github.com/nu9ve/curado/releases/tag/v0.2.0.8">for Windows</a> · <a href="docs/SETUP.md">Install with your agent</a> · <a href="docs/README.md">Documentation</a> · Made by <a href="https://nu9ve.xyz">nu9ve</a></p>

Listen to your local collection, try a transition, or play a whole set from your keyboard. **curado** is a music library and a two-deck console laid out like an all-in-one DJ system, with its own audio engine. Your music stays where it is; curado never moves or edits your files.

![The curado console with two loaded decks, an active auto loop and keyboard badges on every control](docs/assets/console.jpg)

_The console with invented tracks. Each pale badge is the key for that control._

## What you get

**A console to play.** Platters you can scratch, hot cues, slip, reverse, beat jump, and pads for cues, loops, rolls, samples, key shifts and Release FX. Save hot cues that loop, hold a **TRIGGER FX** that follows your pressure, and press **AUTO LOOP** for a loop with no IN or OUT to mark, and pick its length from 1/4 to 32 beats, even while it plays.

**Effects on every channel.** Six color effects and sixteen beat effects, including Stutter and Recycler, different per channel and on the master.

**Your keyboard and your hands at once.** Every control shows its key. Keep playing from the keyboard while dragging a fader or turning a knob, remap anything, or plug in a MIDI controller: one curado knows maps itself, and any other is explored and learned control by control ([MIDI](docs/MIDI.md)). Hold Option to reach the whole mixer with arrows. On a Force Touch trackpad, controls tap as they move and a harder press moves them more finely.

**Your rekordbox USB as it is.** Playlists, covers, grids, keys and hot cues appear when you plug it in. curado only reads it, and it can send your cues back through a `rekordbox.xml`.

|                                                                                                 |                                                                                     |
| ----------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------- |
| ![Console and library side by side, with covers in the track list](docs/assets/mix-library.jpg) | ![Player with cover, waveform, reactive visual and library](docs/assets/player.jpg) |
| **Mix:** one fixed screen, with the library, tools and keyboard map in a side panel.            | **Player:** one deck, a queue with repeat, and a visual that follows the music.     |
| ![The console in the gothic style with a violet accent](docs/assets/console-gothic.jpg)         | ![Appearance settings with styles, themes and colors](docs/assets/settings.jpg)     |
| **Your color in every style:** curado, pixel, gothic, y2k and minimal.                          | **Settings:** appearance, audio output, keyboard and MIDI.                          |

_These show the real interface in a browser with invented tracks and a stand-in for the audio engine. [How they are made](docs/README.md#pictures)._

<details>
<summary>The Metal soundscape</summary>

![curado Metal soundscape](docs/assets/visual-metal.jpg)

_This earlier picture shows the terrain prototype. The development build embeds the scene in the player._

</details>

## Everything it does

- **Listen:** search your library, sort it by any column, save favorites and playlists, play a queue with repeat, or switch to an always-on-top mini player. Covers come from rekordbox or the file, with a dithered pattern otherwise.
- **Mix:** two decks and RX3, DDJ-SB, curado, Compact and Monitor views, eight hot cues per track, beat loops, tempo and phase sync, three-band EQ, filters, trim, crossfader curves and eight samples.
- **Collect:** tracks, loops and stems in one library, with tags, saved searches and a quick select for the pads, with banks. Save a loop without copying audio, mark anything as a sample, and separate tracks into stems with Demucs, optionally, under a space limit you set.
- **Never lose track:** files are recognized when moved or when a drive comes back, and the same content is not listed twice.
- **Match keys at a glance:** each deck's key in color on the screen, with the semitones to the other deck, one press away.
- **Prepare:** BPM, grid, bars and key estimated over the whole track, in letter notation and Camelot. New estimates include a [4/4 refinement](docs/QUALITY.md#dj-grid-comparison). Current grids stay in place. Reanalyzing a track replaces its grid, including manual corrections. You can edit the result by hand. Key lock and ±12-semitone transposition. Tracks whose tempo moves can follow their own beats.
- **Headphones:** with an output of four or more channels, 3 and 4 become a cue bus with mix and level, plus Touch Preview for the selected track.
- **Extra surfaces:** two XY pads with eight modes, by finger, pointer or, if you want, by camera, which is off until you ask and stays on your Mac. Each hand drives its side, nearness is a third axis, and hands and face together run three effects.
- **Bring your drive:** connected drives appear in the sidebar. A rekordbox USB shows its playlists; any other drive can be browsed for audio.
- **Make it yours:** five styles, your own color, light/dark/system themes and waveform options.
- **Visualize** the master in Player, Mini and Mix. Double-click the scene or press `Ctrl + Shift + V` to fill the content area and return. Use `Ctrl + Shift + ← / →` for scenes and `Ctrl + Shift + C` for color. In development, macOS uses Metal for ten scenes, including two reactive 3D sculptures and an aurora. Other platforms use simpler Canvas versions. [Viewer controls](docs/CONTROLS.md#integrated-viewer).
- **Explore:** fractos radio and SoundCloud inside the app. Their web audio is separate from the native mixer.

Local listening and mixing work offline. Web services need internet. There is no WebAudio replacement for the native engine.

The interface starts in Spanish; English is in Settings and still has some native messages in Spanish. BPM, key and grid are estimates you can correct.

> **Early development.** The public downloads are Mac 0.3.0 and Windows 0.2.0.8. Playback has been tested on Apple Silicon and Windows 11 x64. Mac 0.3.0 passes its automated tests, and its [hardware and listening checks](docs/RELEASE-CANDIDATE.md#hardware-checklist) are still to do. So are those of the latest Windows package, and Linux awaits validation. See [current status](docs/STATUS.md) and [what to know first](#before-you-start).

## Download

[Download the latest curado](https://github.com/nu9ve/curado/releases/tag/v0.3.0) for Macs with Apple Silicon and macOS 12 or later, signed and notarized by Apple. Open the `.dmg` and double-click curado: a turntable installs it. Once a day at most, curado checks whether there is a newer version and tells you; it never installs one by itself.

[Download curado for Windows](https://github.com/nu9ve/curado/releases/tag/v0.2.0.8), for Windows 11 x64. It has no public signature yet: Windows warns (**More info → Run anyway**), and the first time the installer, in Spanish, asks you to trust nu9ve's certificate, which needs an administrator. The release explains each step and how to tell us what happened.

There is no Intel Mac or Linux download yet: there, build it from source.

## Install with your agent

Open this repository in your coding agent and paste:

```text
Help me set up curado on this computer. Read AGENTS.md and docs/SETUP.md first,
check my operating system and prerequisites, install from the lockfiles,
and run the required checks. On macOS, build and install the local app with
bun run desktop:install. Do not launch it or interrupt an existing audio session.
Report what passed and what still needs manual verification.
```

The [setup guide](docs/SETUP.md) includes prerequisites, platform differences, troubleshooting and local updates. The [agent guide](AGENTS.md) explains the contracts to preserve when changing code. You do not need to read the architecture to try curado.

### Bienvenido · ¿prefieres español?

curado es un espacio para escuchar tu música y jugar con la mezcla. Puedes darle este repo a tu agente y pedirle: **«Lee AGENTS.md y docs/SETUP.md, revisa los requisitos de mi equipo y ayúdame a instalar curado»**. Tienes la bienvenida, los pasos y un prompt completo en el [README en español](README.es.md).

## Install it yourself

To build curado from source, you need [Bun](https://bun.sh), stable Rust and the [platform prerequisites](docs/PLATFORMS.md). On macOS, use full Xcode plus its command line tools; C++ and libclang are needed for pitch processing.

```sh
git clone https://github.com/nu9ve/curado.git
cd curado
bun install --frozen-lockfile
bun run desktop:install
```

`desktop:install` is **macOS only**. It builds and installs `~/Applications/curado.app`, verifies its local signature and registers it for Spotlight/Raycast. It does not launch the app. Quit an installed instance before updating; the installer will not stop it for you. Launcher indexing may take time. Local signing uses your Apple Development identity (ad hoc if there is none), not notarization.

For a development session on a supported build environment:

```sh
bun run desktop
```

`bun run dev` previews the interface in a browser **without native audio**. On **Windows**, follow [curado on Windows](docs/WINDOWS.md): prerequisites with winget, `bun run windows:release` for [curado's own installer](docs/INSTALLER.md) (one file, per user, and it never closes a playing curado), what is macOS only and how to debug. Linux instructions are in [Platforms](docs/PLATFORMS.md). To update a local Mac build after changing code, run `bun run desktop:install`; use `--no-build` only immediately after a verified build.

## Your first mix

1. Open curado and choose **sesión de prueba** in the sidebar. It generates two short tracks and four samples locally; nothing is downloaded.
2. Switch to **Mezcla**, press `F` and `J` to play each deck, and move the crossfader.
3. Press `B` for a four-beat auto loop and `B` again to leave it. Point to any control to read its hint in the footer.
4. Import your own music when you are ready. Import registers file references, shows its progress file by file and can be cancelled; removing library entries never deletes originals.

For a Pioneer DDJ-SB and rekordbox USB on Mac, follow the [MIDI and audio setup and checks](docs/MIDI.md#macos-hardware-check).

Each hand plays its own deck, with the same finger for the same job:

| Action         | Deck 1    | Deck 2    | With Shift  | With Control |
| -------------- | --------- | --------- | ----------- | ------------ |
| Play/pause     | `F`       | `J`       |             |              |
| Cue            | `D`       | `K`       |             |              |
| Sync           | `G`       | `H`       | master deck | key lock     |
| Hot cues A–D   | `1 2 3 4` | `7 8 9 0` | save        | delete       |
| Hot cues E–H   | `Q W E R` | `U I O P` | save        | delete       |
| Auto loop      | `B`       | `N`       | shorter     | longer       |
| Loop in / out  | `Z` `X`   | `/` `.`   | ½ / 2×      |              |
| Reloop         | `C`       | `,`       | quantize    |              |
| Nudge          | `A` `S`   | `L` `;`   | one beat    | four beats   |
| Slip           | `V`       | `M`       | reverse     |              |
| Beat FX on/off | `T`       | `Y`       |             |              |

`Space` stops or starts the whole mix. `↑ ↓` moves through the list and `Shift + ← →` loads the selected track into deck 1 or 2. `Control + ← ↓ →` moves the crossfader. `Option` with a hot cue's number fires a sample. `Option` with a control's key and arrows sets the mixer: ↑ top, ↓ silent, ← → center. `Esc` silences the native audio, not web audio. Hold `Option` while you drag a knob or fader to fine-tune it; with arrows, `Shift` takes larger steps. Keys keep working while you drag a control, or right after you touch one. Remap them in **Configuración → Teclado**. See [Controls](docs/CONTROLS.md) for sync, key lock, MIDI and recovery.

## Before you start

- Tracks load fully into memory, about 21 MiB per minute: up to about **90 minutes per track** and 3 GiB in total. Nothing depends on the disk during a set.
- Effects are measured. Playback and mixing have been heard on the maintainer's system, but nothing was compared side by side with the hardware it takes after.
- The DDJ-SB opened a four-channel CoreAudio stream and acknowledged a cue command in a silent test. Listening to separate master and headphones, camera tracking with a real camera, and trackpad pressure still need hardware checks. A device lost during a set is recovered by hand. With no output at launch, the engine starts once one appears.
- rekordbox USBs are read only, and USBs with only the newer OneLibrary database show as plain files. Cues reach rekordbox through an XML export that has not been tried in rekordbox yet, so back up its library first. USB tracks with no certain original on the computer arrive there as other tracks.
- BPM, grid and key estimates are measured against rekordbox's and can be wrong: check them before mixing. Tempo-following is opt-in per track because it fires on some steady ones. On a transposed track, very low notes can sit slightly sharp.
- Web playback and login inside the app still need real validation. Web audio bypasses the local master, effects, sync and panic.

## What comes next

We’re testing installation and updates on Mac and Windows. In the development build, a failed output change keeps your queue intact. After a disconnect, choose an available device in Settings → Audio, apply it and press Play to resume. After a restart, both decks return paused with their positions and regular loops. Player remembers your queue and repeat setting. [Edit the queue](docs/CONTROLS.md#resume-and-edit-the-queue) to move, remove or shuffle upcoming tracks without changing the playlist.

You can also [reorder a saved playlist](docs/CONTROLS.md#playlist-order) or save a column sort. The current queue keeps its own order. On macOS, start playback in Player to use media keys and Now Playing. Switching to Mix releases those controls. Physical key routing still needs checking.

In the development build, the [default pad keys](docs/CONTROLS.md#default-keyboard) follow each deck’s visible mode in Mix. Mapped MIDI actions light matching controls. Disconnecting a controller releases held rolls, jogs and momentary effects. Testing with physical controllers and separate headphone monitoring remains open.

In the development build, open **Player → Library → nüün**, choose a project and a track, then select **Add or relink**. curado verifies the file and remembers its location. Keep the original available. You can still import music without nüün.

In **Mix**, separate a track into four parts and choose **Stems → A** or **Stems → B**. Switch each part on or off as you play. **Original** restores the source recording. See [live stems](docs/CONTROLS.md#live-stems).

**From rekordbox** reads a local XML file and matches tracks already in your library. It can add cues, loops, simple grids and playlists. [Review the limits](docs/CONTROLS.md#importing-from-rekordbox) and back up before exchanging data. Testing with rekordbox and a physical player remains on the [roadmap](docs/ROADMAP.md).

## Build with us

The sound runs in a Rust engine (CPAL + Symphonia); Tauri and React handle the desktop interface. Decoding and analysis stay outside the audio callback, and everything inside it is preallocated. The engine owns transport and position; the UI displays snapshots. The viewer reads master telemetry from a worker. The camera stays in its own native helper.

Start with [AGENTS.md](AGENTS.md), then [Setup](docs/SETUP.md) and the [documentation map](docs/README.md). Record evidence and limits with every change. Passing a build is not a listening test.

```sh
bun run check
bun run core:check
bun run build
bun run format:check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
```

## License and credits

Made by [nu9ve](https://nu9ve.xyz). curado's own code is licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option, like the rest of nu9ve's open code. Dependencies, fonts and the pinned [nu9ve/core](vendor/nu9ve-core/SOURCE) copy keep their own licenses.

The names curado and nu9ve and their logos and icons are trademarks: the license covers the code, not their use to identify another product. A fork takes its own name and icon. See [Licensing](docs/LICENSING.md) for dependency obligations and what a public release still needs.
