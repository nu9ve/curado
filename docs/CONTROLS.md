# Using curado

The current UI labels are Spanish. This guide explains them in English and preserves labels you need to find on screen. For installation, see [Setup](SETUP.md).

## First session

1. Open your installed `~/Applications/curado.app` or the freshly built `target/release/bundle/macos/curado.app` on macOS.
2. Choose **sesión de prueba** near the bottom of the sidebar. It generates two 32-second tracks and four samples in the app data directory, registers them and loads all six slots. No music is downloaded.
3. Press Play in **Reproductor**. Use **Importar música** or **Carpeta** for your own files.
4. Select a row and load A/B. Double-click loads A, then press Play. Loading stops/resets only the destination slot.
5. Create a playlist with sidebar +; double-click its name to rename. Select a track and use “Añadir a playlist.” “Escuchar selección” plays filtered tracks in order from the first, with repeat off/all/one.
6. Switch to **Mezcla**. In the classic view, select a track and press + on a sample pad. In **cabina**, select **SAMPLER** above either deck's pads and click an empty pad to load the selection; Shift-click a loaded pad to replace it.
7. The [integrated viewer](#integrated-viewer) follows the master. Its eye button switches rendering off and on.
8. The topbar picture-in-picture button enters the always-on-top **mini view**; expand restores full view and previous size.

## Integrated viewer

In the development build, load a track and press Play below the scene. The viewer follows the native master, including Mix effects. The default is **Anémona**. Drag the scene to adjust its camera. Double-click or use the expand button to fill the content sheet. The expanded controls adjust speed, response and glow, reset the camera and play or pause the loaded deck. Mix has separate A and B buttons. Resizing the viewer sends no transport or queue command.

In Mini, click the animated thumbnail to return to the full window with the viewer expanded. Mini's own restore button returns to the previous layout. In Mix or after scrolling past the scene, click the thumbnail in the header. The viewer yields to dialogs and the isolated web browser.

| Keys                   | Action                                                |
| ---------------------- | ----------------------------------------------------- |
| `Ctrl + Shift + V`     | Expand or return                                      |
| `Ctrl + Shift + ← / →` | Previous or next scene                                |
| `Ctrl + Shift + C`     | Cycle through the skin color, glacier, amber and iris |

Fields, dialogs and user-assigned deck shortcuts take precedence. `Esc` keeps the emergency mute. Circular arrows rotate scenes every 30 seconds. Scene, palette, rotation and sliders are local preferences. Switching palette leaves the app color intact. Reduced motion skips size interpolation and stops time-driven drift. Turn off the viewer with the eye to stop audio-reactive movement too. Metal can temporarily reduce detail and frame rate during demanding playback. This leaves audio settings and playback speed unchanged.

## Resume and edit the queue

In the development build, quit curado normally and reopen it. Wait for your tracks to load, then press **Play**. A and B return paused with their source positions and ordinary loops. The Player remembers the queue, including repeat and shuffle order. Closing the window can leave curado running in the tray. A full quit is required to exercise restart.

In **Reproductor**, start **Escuchar selección**. Under the transport, open **Editar cola**. Use the arrows to move an upcoming track or the × to remove it from this queue. **Aleatorio** shuffles only the upcoming tracks. The repeat menu applies immediately. **Vaciar cola** lets the current track continue. These edits leave playlists and files untouched. Previous and next in the footer and mini view follow the queue and preserve pause. Only repeat-all wraps. A manual load to A, switching modes or panic ends the queue.

If a drive is missing at startup, check the notice, reconnect it and reopen curado before loading a replacement. Removed library entries drop out of the saved order. Use **Reubicar** for a moved file. A missing file later in the queue can still stop automatic advance.

## Playlist order

In a local playlist, select a track. Use the arrows to move it up, down, to the start or to the end. Each move saves immediately. **Deshacer orden** reverses the last reorder while that playlist view is still open and the order matches. The current playback queue keeps its own copy. Start **Escuchar selección** again to use the new order.

Click a column to preview its order. **Guardar orden** makes that order permanent. **Volver al orden guardado** clears the sort. With a search or filter, only matching tracks exchange places. The other tracks stay put. The table shows 500 playlist tracks per page. Reordering and playback apply to the full set of matches, including later pages. Connected rekordbox playlists remain read-only.

## Mac media keys

Start a local track in **Reproductor**. macOS can then route play, pause, toggle, previous, next and playback position changes to deck A, even with the window hidden. A stop command pauses the track. An active queue follows its order and repeat boundaries. Without a queue, the system buttons step through local tracks by title, wrapping at the ends. A paused skip stays paused.

A paused restart leaves system playback controls alone until playback begins. Switching to **Mezcla**, losing audio output or quitting releases the system session. Returning to Player while A is playing makes it eligible again. These commands do not target deck B, samples or embedded web players. Physical keys, headsets and Control Center still need manual verification.

## Mixing console

Layout follows your keyboard: **A left, B right, mixer center, samples below**.

**cabina** follows the layout of an all-in-one like the RX3. These work:

- **Screen:** waveforms, the deck's time, tempo and key, Beat FX state and divisions to touch; the overview seeks. **SOURCE, BROWSE, TAG LIST, PLAYLIST, SEARCH** act on the side panel and **MENU** opens settings.
- **Selector:** turn it to move through the listed tracks; **LOAD 1/2** loads the selection and **TAG TRACK** marks it as a favorite.
- **Platter:** drag around the record to scratch, or with **VINYL** off to bend the tempo. The edge and a scroll gesture always bend. **JOG ADJUST** sets how far a turn goes; **VINYL SPEED** winds the record down on pause.
- **Deck:** **IN, OUT, RELOOP/EXIT**, **1/2X** and **2X** (in a loop they resize it; otherwise they call the previous or next cue), **SLIP**, **QUANTIZE**, **REV**, **TRACK SEARCH** (previous or next track), **SEARCH** (one beat), **SYNC, MASTER**, tempo range, **MASTER TEMPO** (key lock).
- **AUTO LOOP:** above each deck, one press starts a loop from where the music is, with no **IN** or **OUT** to mark, and another leaves it. The row below picks its length from 1/4 to 32 beats, starting one or resizing the one playing from its start. Keys: `B` and `N`, Shift shorter, Control longer, also before there is a loop. Without a BPM it is dimmed.
- **Pads:** **HOT CUE** (empty saves, saved calls, SHIFT deletes), **BEAT LOOP**, **SLIP LOOP** (hold to repeat; on release the track returns to where it would have been), **BEAT JUMP**. With **SHIFT**, or the small label under each: **KEYBOARD** (plays hot cue A at a pitch), **KEY SHIFT**, **RELEASE FX**, which pressed again gives **PAD FX** (hold an effect), and **SAMPLER** (eight shared samples; Alt-click stops one, Shift-click replaces it).
- **LOOP CUE:** hot cues that loop, in the same A–H as the others and marked ↻. An empty pad saves the loop playing or, without one, a new one from here with the auto loop's length, and the track carries on; a saved pad enters it; **SHIFT** deletes. In **HOT CUE**, or with Shift and a number, saving during a loop also keeps the loop.
- **TRIGGER FX:** an effect while the pad is held: echo, reverb, ping pong, flanger, phaser, filter, trans, roll. It plays on the channel's own touch unit, at the division set on its Beat FX, so the Beat FX and the three FX slots keep running as they were. It starts gentle; press harder on a Force Touch trackpad, or drag upward, for more. Letting go stops the effect, never the track. Shift or **SHIFT** keeps it on until touched again.
- **Release FX:** end a track with Brake or Spin, short or long, Echo Out or Mute, and the deck stops. Echo Out rings on the touch unit, leaving the channel's Beat FX alone. **BUILD UP** and **DUCKING** last while held.
- **Screen:** three effects to choose at a touch and the **X-PAD**: slide for the division, and the effect runs while a finger is down. The overview shows sections as colored marks: an energy estimate, not a real reading of the song's structure.
- **Mixer:** **TRIM**, EQ, **COLOR**, faders and **CROSSFADER CURVE**. **SOUND COLOR FX** applies to both channels; its **1** and **2** to one, so they can differ. **PARAMETER** sets its character per channel. The knob does nothing at its center.
- **BEAT FX:** **CH SELECT** chooses channel 1, 2 or master, which run independently. Then **BEAT**, **TAP** (Shift-click returns to the track's tempo), the effect dial, **TIME**, **LEVEL / DEPTH** and **ON/OFF**. On PITCH, divisions choose an interval. Delay, Echo, Ping Pong, Spiral, Reverb, Helix, Dub Echo and Space keep a tail. **AUTO GAIN** matches levels to −14 LUFS and is off by default.
- **FX 1 · 2 · 3** (in **herramientas**, curado layout): three more effects per channel that can be on at once, next to the filter and the Beat FX. Each picks its effect and has its own **FX n** button; **LEVEL / DEPTH** and the division serve all three, as the DDJ-SB's FX knob does. They start as Echo, Reverb and Flanger.

**Above the console** there are panels the hardware has no room for: **SAMPLES** with its level, **XY 1** and **XY 2**, and **CONEXIONES** with MIDI activity, the audio output, the cue output and drives. An XY surface moves two parameters at once, one per channel with two fingers on a touchscreen, and returns to neutral on release. Its point also follows MIDI and the knobs. Its modes are COLOR, FILTER, BEAT FX and EQ.

**Camera:** in **CONEXIONES**, **MANOS** or **CARA** drive the XY surfaces; off every time curado opens. Each hand moves the surface on its side and acts while pinching; a face moves XY 1 and acts on leaning in. **VER** shows the picture in the panel and **XY** shows each side faintly inside its surface. Each half of the view is a whole surface, so a hand reaches all of its own. It stops by itself when you leave Mix or switch to another app, the camera light goes off, and it comes back on return. Images stay on your Mac.

**Surfaces:** each XY has **COLOR, FILTER, BEAT FX, EQ** and **STUTTER, RECYCLE, GATE, PITCH**. In these last four, x is the division and y the level; they play on the channel's touch unit, so the dial's effect is never changed, and letting go turns them off.

**Stutter and Recycler:** two Beat FX. **STUTTER** strikes a slice on each division with air between, and takes a new one every four hits. **RECYCLER** plays earlier slices of the last moments out of order, some backward. It records from when it is chosen, so it needs a moment of history. **TIME** sets the slice in both. Also on **TRIGGER FX**.

**Nearness:** while pinching, bringing a hand nearer or farther than where the pinch began is a third axis. With the camera running, the **Z** button on each surface chooses filter (farther low pass, nearer high pass), echo (nearer is more) or nothing.

**TODO:** tracks hands and face at once, for three effects, at about twice the CPU. Each hand works its surface. Leaning in plays the effect chosen under **CARA**: x for division, y for level, nearer for more depth. It goes to the channel whose hand is pinching, as a second effect, or to the master when no hand or both are. If that hand is already on a Beat FX surface, it goes to the master too.

**Touch:** on a Force Touch trackpad, controls tap as they move: a light notch per step, a snap at a center or origin, a stop at each end. Dials, the XY grid and platter dimples have their own. **toques** turns them off. Pressing harder on a knob or slider moves it up to 4× more finely, like Option, and both multiply. A Magic Mouse has no way to tap or sense pressure.

**Headphones:** with an output of 4 or more channels, 3 and 4 are the cue: channel **CUE**, **MASTER**, **MIXING** and **LEVEL**. Holding the waveform of the selected track in **información** is **TOUCH PREVIEW**: it goes to the headphones, or at half level through the speakers on a stereo output, and says so.

Dimmed controls (mic, AUX, input switches, booth, LINK) have no function: they need other inputs and outputs. **herramientas** in the side panel holds curado's own LP/HP, echo, grid and key editing, linked transport, sample levels and the full mixer. The **curado** layout has the same pad modes, slip, reverse and scratch, and **ROLL ▸ / ROLL ↺** (a roll returns to where the track would be, or carries on from what it repeated); while a roll or slip loop plays, the detailed waveform shows what plays on top and the track's real time below, with color and beat effects in **herramientas**.

## Mixing screen

In **Mezcla** nothing scrolls but the lists. The console fills the left and adjusts to the space. Drag the divider, or use arrow keys on it, to change widths; double-click resets it. The panel button collapses the side panel for focus,.

The side panel has **información** at the top, which also compares the selected track's tempo and key with the master, and tabs for **biblioteca**, **herramientas** (deck effects, tempo, key, linked transport, samples) and **teclado**. **Fuente** reaches any list, including a drive's playlists.

The button in the header compacts the sidebar to a rail. Mezcla and Reproductor each remember their own choice.

- Two detailed waveforms show 8 s with a centered playhead; click to seek relative to center. Bass is blue, mids amber, highs white; RGB/mono alternatives are in Appearance.
- Each deck has title/remaining time, full waveform with numbered cues/loop, a platter rotating with engine position (click toggles play), eight hot cues, transport, nudge, loop/IN/OUT and an outer vertical pitch control (±50%, double-click resets).
- Per-channel HI/MID/LOW (unity at center), FILTER (LP; rightmost is off), ECHO, dB LED meter and vertical volume fader. Vertical master/meter, panic and horizontal crossfader with ← ↓ → controls. Additional HP and beat-echo controls are described below.
- Clickable keyboard map: A coral, B complementary, samples amber, mixer neutral; keys illuminate on input.

Mixer **A + B** controls play both, pause both or trigger both first cues. One action changes A/B before the same block's first sample. Each retains its own cue/rate; linked transport alone does not set BPM or align beats. Samples, crossfader and a zero master are unaffected.

Deck diagnostics distinguish paused, EOF, playing, zero master/channel, outside crossfader and output error. “Reproduciendo” describes transport, not guaranteed audible signal. Channel meters are before crossfader/master.

Knobs/faders: vertical drag (Option = fine; Alt on Windows and Linux), wheel, arrows (Option = a tenth of a step, Shift = four steps; Page Up/Down = four steps), Home = default, double-click = reset. These are the suite's modifiers (nu9ve-interaction-v1 §2). While a pointer is down, Option is the fine drag and does not open the mixer's Option keys. Dragging displays local input until control returns to engine snapshots. Keyboard feedback illuminates the control and shows a key/action HUD; blocked mode actions show “no disponible” and send nothing.

## Keys on the screen

Beside each waveform, the deck's key on the Camelot wheel in color: close numbers look alike, and major is lighter. It shows what sounds now, with transposition and, without key lock, tempo. A small number by **DECK** is the transposition. Under the key is the difference to the other deck in semitones, the shorter way: **=** already fits, green mixes as it is, amber clashes. Press it to transpose that deck to the other's wheel number, without touching key lock; Shift goes the other way, such as −7 instead of +5.

## Default keyboard

Each hand plays its own deck, with the same finger for the same job. In **cabina** every control shows its key on a small badge; **teclas** in the toolbar hides them.

|                | Left, deck 1 | Right, deck 2 | Shift       | Control    |
| -------------- | ------------ | ------------- | ----------- | ---------- |
| Hot cues A–D   | `1 2 3 4`    | `7 8 9 0`     | save        | delete     |
| Hot cues E–H   | `Q W E R`    | `U I O P`     | save        | delete     |
| Play / pause   | `F`          | `J`           |             |            |
| Cue            | `D`          | `K`           |             |            |
| Sync           | `G`          | `H`           | master deck | key lock   |
| Nudge          | `A` `S`      | `L` `;`       | one beat    | four beats |
| Loop in / out  | `Z` `X`      | `/` `.`       | ½ / 2×      |            |
| Reloop         | `C`          | `,`           | quantize    |            |
| Slip           | `V`          | `M`           | reverse     |            |
| Beat FX on/off | `T`          | `Y`           |             |            |
| Auto loop      | `B`          | `N`           | shorter     | longer     |

In Mix, the two hot cue rows above follow the pad mode visible on each deck. RX3, classic and Compact use eight keys per deck. DDJ-SB uses the four numbers on each side. The other four keys keep their cue bindings. Monitor, dedicated CUE (`D` and `K`), Ctrl-delete, Option-samples and reassigned shortcuts retain their usual actions.

- **Hot Cue and Loop Cue.** In RX3 and DDJ-SB, a plain key saves an empty pad and recalls a saved pad. Keyboard Shift saves again. An active on-screen SHIFT clears a saved cue. Classic and Compact keep the regular cue bindings.
- **Loop, Jump and pitch.** Read the values in pad order. Keyboard mode transposes and fires cue A. DDJ-SB Shift selects the secondary loop functions.
- **Roll, Trigger FX and Release FX.** Hold to roll, trigger an effect, build up or duck. Release the key to finish. Shift latches a Trigger FX until pressed again. Other Release FX run once. The latest roll size owns the release.
- **Sampler.** An empty pad loads the selection. Shift replaces a sample. RX3 shares S1–S8 across decks. On DDJ-SB the numbers reach S1–S4 on A and S5–S8 on B.

- **Space:** stops whatever is playing, or starts both decks. In the player it is the one deck.
- **↑ ↓:** moves through the list on the panel as shown, with its search and sort, on a drive too; hold it to run. **Shift + ↑ ↓** jumps eight.
- **Shift + ← →:** loads the selection into deck 1 or 2.
- **Control + ← ↓ →:** crossfader to A, center or B.
- **Option + a hot cue's number:** fires samples 1–8. **Option + B:** master Beat FX. **Escape:** mutes all.
- **The mixer, with Option:** hold Option and the console shows its keys. Tap a control, then use arrows until you let go: **↑** top, **↓** silent, **← →** center, **Shift + ↑ ↓** in steps. Effects: **← →** choose, **↑ ↓** on or off (for divisions, longer or shorter). The fader's ↑ stops at unity; Shift goes beyond.

| With Option                       | Deck 1      | Deck 2      |
| --------------------------------- | ----------- | ----------- |
| HI / MID / LOW                    | `Q` `A` `Z` | `P` `;` `/` |
| TRIM / COLOR / FADER              | `W` `S` `X` | `O` `L` `.` |
| Color effect / Beat FX / division | `E` `D` `C` | `I` `K` `,` |
| PARAMETER / LEVEL-DEPTH           | `R` `F`     | `U` `J`     |

`Option + G` is master level and `Option + H` sampler level.

- Command is left to the system. Keys hit hot cues whatever mode the pads are in. **Settings** reassigns any of these, with Shift, Control or Option.

A **hot cue jumps and plays**, including from pause/EOF; retrigger never toggles pause. It sounds exactly where you saved it, at full level, about 3 ms after the command. The eight positions start empty. A saved cue can sit at the very start of the track. A cue saved as a loop also starts looping, marked ↻; pressing one you never saved starts at the track's first sound, on the nearest beat with Q on. Shift-click saves without playing. Waveform seek preserves pause/play; focused waveform arrows seek 5 s, Option 0.5 s and Shift 20 s. Cue/seek/nudge outside a loop disables it; inside preserves it. With BPM, Loop uses selected beats; without a grid it falls back to up to four seconds. Q aligns boundaries to the nearest beat and prevents partial tail loops. Loop boundaries are faded so they do not click, and the attack at the start of the loop stays intact. Nudge changes position, not jog inertia.

Hotkeys use physical codes while the local window is focused. They work during a drag and right after touching any control, several at a time: with a pointer down, a modifier that means nothing for that key is ignored, so Option held for a fine drag does not swallow `F`. Typing in a field does not trigger them, and pressing anywhere else gives the keyboard back. A control reached with Tab keeps Space, Enter and arrows, while letters still play the mix. List rows never take arrows. **Configuración → Teclado** remaps and detects conflicts. Player disables B/sample hotkeys. After panic, restore master and resume playback yourself. Web content has separate focus and audio.

## BPM, key and harmonic mixing

Import estimates BPM, beat offset, bars and key over the whole track. Library shows original BPM, standard letter notation (C, C♯, Am…) and Camelot. Old automatic estimates before v3 update on load. Current grids, manual edits and imports stay in place. To try the [new 4/4 detector](QUALITY.md#dj-grid-comparison) on an existing v3 estimate, use **reanalyze** on that track. Open **beatgrid / análisis** to edit BPM (×2/÷2), mark “beat aquí” or “compás aquí,” select key or reanalyze. Reanalysis replaces the selected grid, including manual corrections or an imported grid. Saving leaves the original file untouched. Waveforms mark bar starts with a heavier line. Periodicity shows how clearly the track pulses: below about 20% check the grid, because the tempo is often wrong; it is evidence, not an accuracy percentage. Some music has no useful global BPM/key.

- **MASTER** selects reference; **SYNC** on the other deck matches tempo/phase without starting it, taking the shortest way to the master's beat. A paused follower keeps its position and aligns when it starts. Set BPM on master. Manually moving follower speed disables sync. Nudging either deck adjusts the relative phase by ear until a master cue, SYNC or another event realigns it; sync does not correct drift continuously. Rate range is 0.5×–1.5×; absolute tempo accepts 40–300 BPM within that rate range.
- **Q** starts enabled. Saving a cue, IN, OUT and loops use the nearest beat; sizes run from 1/4 to 32 beats. A cue already saved is never moved by Q. Near EOF, loops move to keep full beats or refuse if none fit. With SYNC+Q, a follower cue waits for the next master beat, shows “en espera” and plays from its nearest beat to keep phase. Panic/linked pause cancel it; silence must not be followed by a deferred restart.
- **Key lock** starts enabled. −/+ transpose semitones without BPM changes; center resets to 0. Displayed key follows applied tuning; without key lock, varispeed contributes cents. **Key sync** matches master tonic or relative key if modes differ, requires master key lock and does not turn minor into major. It is a one-time adjustment, not continuous following.
- Tempo and key changes apply at once, also while syncing. Very low notes can sit slightly sharp when transposed; key lock alone keeps pitch exact.
- **HP** is independent of LP. **ECHO · BEATS** offers 0.25/0.5/0.75/1/2 beats using output BPM, or 120 BPM without analysis. Smoothed delay-time changes may sweep the repeats' pitch.

Loading resets that deck's tempo/transpose/key lock/sync but keeps FX; loading master disables follower sync. Player entry cancels sync/pending cues and returns master to A. Check the grid before mixing: one BPM cannot synchronize variable-tempo music. Tempos near 70–90 and 140–180 BPM can read at half or double, which ×2/÷2 fixes, and detected bars are a first guess. Extreme pitch changes may affect transients/timbre. Real-music validation remains pending.

## Pieces: tracks, loops, stems and samples

Everything lives in one library. The chips above the list narrow it to **pistas, loops, stems** or **samples**, and to your tags; search reads tags too. **+ guardar búsqueda** keeps a search as a collection in the sidebar and under **Fuente**.

- **Selecting a piece** shows **sample**, which marks it for the pads, its tags, **+ etiqueta**, **Separar** and, if its file is lost, **Reubicar…**.
- **A loop** copies no audio. **+** beside **AUTO LOOP**, or `Control + C` and `Control + ,`, saves the deck's loop. The same stretch twice is one piece. In a deck, its hot cue A plays it as a loop.
- **Samples:** **LISTA** in **SAMPLES** opens the quick select. Choose a pad, narrow by **SAMPLE**, **LARGO** (up to 5, 15 or 30 s), **PISTA** (what came from the master's track), **TONO** (what mixes with the master's key) or a tag, and touch a row to load it. ★ marks it. **1 2 3 4** are banks: a click loads its pads, Shift saves the current ones, and `Option + [` and `]` move between them. Pads a bank leaves empty keep what they hold.
- **Stems:** **Separar** in the selection, with 4 or 6 stems. It runs apart from the music, one at a time, and can be cancelled; the first use of a model downloads it. They keep their track's grid, key and cues. **Configuración → Audio → stems** shows the engine, the folder and the limit. Past the limit the oldest unmarked ones go, and can be made again. Removing a stem deletes its file, the only case in which curado deletes one.
- **Moved files:** an entry whose file is gone is crossed out, and **Buscar movidas** looks through your music folders and drives. It takes back only what it can show is the same; with two copies you choose with **Reubicar…**. A drive that is not connected is only noted as such. Cues, tags and playlists stay, since they belong to the entry.
- **Importing** the same content twice does not add it. Existing duplicates are counted above the list to review.

## Sorting lists

Click a column in any track list to sort by it: once upward, again downward, a third time back to the list's own order. In the player **#** also goes back. **pista** and **artista** sort separately, and key follows the Camelot wheel. The choice applies to every list and stays between launches, and tracks with no value stay last. A playlist's saved order does not change. **Play selection** and the arrow keys go in the order shown.

## Live stems

1. In **Mezcla**, select a local track. Choose **4 stems** or the slower four-part model, then **Separar**. The optional [separation engine](SETUP.md#optional-stems) prepares the parts before performance.
2. Keep the source selected and the same model chosen. Once all parts are registered, use **Stems → A** or **Stems → B**. Normal deck loads use only the original. An unavailable, damaged or oversized set leaves the previous deck intact.
3. Toggle **Batería**, **Bajo**, **Otros** and **Voz** above the decks. Active buttons show the parts that play. Switching all off keeps the timeline moving. Existing effects may still ring out. **Original** restores the recording. Cue points, seeks, loops and tempo follow the source.

Each deck has its own selection. A device recovery retains it paused. Returning to Player, loading another track or restarting the app resets it. Six-part separations and separated loops remain available as individual pieces. Test memory and sound before a set.

## USB drives and rekordbox

Connected drives appear in the sidebar under **dispositivos** within a couple of seconds. curado never writes to them: what you change here stays in curado until you export it.

- **rekordbox USB:** select it to see **todas las pistas**, its playlists and **archivos**. Double-click or use A/B to load. The track arrives with rekordbox's BPM, grid, bars, key and hot cues with their colors, and memory cues appear as small marks on the overview. The analysis label then reads **rekordbox**.
- **Any drive:** **archivos** browses folders with audio and hides everything else. Tracks without rekordbox data get curado's own analysis.
- **Unplugging:** whatever is loaded keeps playing, since it is in memory. A new rekordbox export updates cues and grids, except those you edited in curado.

Loading a track here does not add it to your library. Import it on purpose if you want that.

## Importing from rekordbox

Import your audio into curado first. Select **De rekordbox**, choose a local XML export, check the track and playlist counts and confirm. The result reports matches, marks, grids, new playlists and skipped data. If nothing matches, check that the XML points to the same local files. curado never opens media paths supplied by the XML.

Hot cues A–H, memory cues, loops, labels and RGB colors can fill an empty cue set. Existing cue edits, loaded tracks and manually corrected or imported grids stay protected. Only one 4/4 tempo section is supported. Playlist folders are flattened and new names start with **rekordbox ·**. A playlist with the same name is left as it is. Back up both libraries before exchanging data.

## Sending cues to rekordbox

**A rekordbox** in the library saves a `rekordbox.xml` wherever you choose. It holds tracks with cues or loops set here or grids corrected by hand, plus your playlists, in a `curado` folder. Importing has not been tried in rekordbox yet, so back up its library first and start with one or two tracks:

1. In rekordbox, **Preferences > Advanced > Database > rekordbox xml > Imported Library**: choose the file.
2. **Preferences > View > Layout**: enable **rekordbox xml**, then restart rekordbox if the tree does not show it.
3. In the **rekordbox xml** tree open **curado > curado cues**, select the tracks, right-click and use **Import To Collection**. Importing only a playlist reportedly does not update tracks rekordbox already has.

An import can replace a track's cues and grid in rekordbox, so a track prepared there and also edited here keeps curado's version. The message after exporting says how many USB tracks found their original on this computer; the others would arrive as another track on the USB.

## Context footer

The footer stays outside content scroll. Hover or Tab-focus a control to see name/function/current shortcuts. **Más info** expands tips in the footer, reserving sheet height and moving notices. Tone follows deck/theme. Escape inside expanded help closes it and returns focus to its button without panic.

Help preserves the previous control while entering the help panel. Exact `data-action` slot/type/value identifies audio actions; generic controls use label/title and fallback text. Tips are maintained in `src/lib/hints.ts`, associated through `data-help`, not automatically generated. Mini view omits the footer.

## MIDI

The MIDI line in the keyboard display names recent mapped actions. Matching controls flash. The engine snapshot still owns the lasting on/off indications. On disconnect, allow one scan interval (up to about two seconds) for held controls to release. A deliberate toggle stays set. See [held controls](MIDI.md#held-controls-and-feedback).

**Configuración → MIDI**: choose the port. A controller curado knows maps itself (today the Pioneer DDJ-SB) and is remembered: it connects at launch and whenever it is plugged in again. **Volver al preset** puts its preset back; **Borrar los mapeos de este equipo** clears them.

For any other controller, keyboard or pad unit:

- **Medir ruido**: 3 s touching nothing, so controls that move by themselves are noted.
- Move one control at a time: **Último control** says what it is (button, 7- or 14-bit fader/knob, relative encoder) and **Ver controles vistos** lists all of them with what they do.
- **Aprender**: choose an action, move the control and let go. Learning a control again replaces what it did.
- **Asistente: controlador DJ** asks for each common control in turn; **Asistente: teclado o pads** maps samples and hot cues. **Saltar** skips what the unit lacks.

A jog scratches while its top is touched and bends the tempo otherwise. The browse knob and LOAD move and load the list like the arrows. Toggles (sync, key lock, headphone cue, slip, roll slip, reverse, Beat FX, FX 1–3) flip what the engine reports. On the DDJ-SB each side's three FX buttons switch that channel's FX 1, 2 and 3 and its FX knob is their shared level; slip and reverse are on the screen and keys. Player mode still blocks deck B and samples through MIDI. Track cues are shared across decks holding the same track. Not yet: controller lights, MIDI Clock, SysEx. On Windows, close other DJ software: only one program can open a MIDI port. How detection works and how to add a controller: [MIDI](MIDI.md).

## Radio and web services

Sidebar **radio / web** shows fractos inside curado; fractos/SoundCloud buttons switch the integrated browser. Desktop and internet required. Exact service/widget domains only, incognito, no popups/downloads; some logins/links can be blocked. Actual player compatibility remains unverified.

Players control their own web audio, outside local master/crossfader/FX/sync/Escape. **detener audio web**, switching service, leaving radio/web or entering mini closes the browser and stops it. Returning starts a new session. Settings/playlist dialogs hide it temporarily while audio continues. Local decks/queue retain their state; web focus does not deliver keys to local hotkeys.

## Audio and background behavior

The **LIM** lamp in the master section lights while the limiter turns the mix down and shows the reduction in dB. A little on the hits is normal; red (6 dB or more) flattens the mix, so lower channels, EQ or master. **Configuración → Audio** shows backend/sample rate/callbacks, limited frames and hard clipping, which should stay at zero. Start with the automatic buffer. With both decks playing, try changing tempo and switching stems under load. If you hear interruptions at 128 or 256 frames, try a larger buffer before a set. Applying a change pauses the decks. Bluetooth adds latency the app cannot remove.

Closing the main window hides it when the tray or menu bar is available. The tray can show the window, play or pause A, silence native audio or quit. Quitting ends the session.

In the development build, after an output failure open **Configuración → Audio**. Reconnect the interface, refresh devices, select the output and choose **Aplicar / recuperar audio**. Check master and cue routing before pressing Play. The decks and samples return paused. Regular loops and the queue carry over. Preview, sync and performance effects reset. A failed change leaves a working output in place. If the system default changes on Mac, reapply the default to use the new device. Relinking a missing file is a separate library operation.

## Appearance

**Configuración → Apariencia** offers curado/pixel/gothic/y2k/minimal styles, light/dark/system, neutral/tonal/high contrast, typography, dither/soft/flat texture, waveform and preset/picker/hex/HSV color. Defaults: curado, `#d66154`. Saves automatically; Escape closes Settings. macOS integrates native header controls/drag area without a separate title strip. See [Themes](THEMES.md).
