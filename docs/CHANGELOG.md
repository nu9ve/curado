# Change history

## 0.3.0.9 · 2027-01-02 · Windows

[Published for Windows 11 x64](https://github.com/nu9ve/curado/releases/tag/v0.3.0.9) from `73a4c07`, with a self-signed certificate. It is 0.3.0 with what Windows needed to build: the notice of newer versions looks for its bundle there too, and the library tests close what they delete. [What was checked and what was not](STATUS.md#0309-for-windows).

## 0.3.0 · 2027-01-02 · Mac

[Published for Apple Silicon](https://github.com/nu9ve/curado/releases/tag/v0.3.0), signed and notarized, from `ff4e739`. It gathers everything below down to 0.2.0 that is not for Windows. [What was checked and what was not](STATUS.md#030-for-mac).

## 2027-01-02 · curado says when there is a newer version

- Once a day at most, curado checks its public releases and shows a notice with «Descargar…», «Después» and «Omitir esta versión». It never downloads or installs by itself. [Details](DECISIONS.md#adr-079--say-when-there-is-a-newer-version-and-nothing-else--accepted-2027-01-02).
- «Buscar actualizaciones…» in the app menu and Settings → Avisos always says what it found. The same page turns the automatic check off.

## 2027-01-02 · The library survives damage and a full disk

- A damaged library no longer stops curado from opening. curado restores the last daily copy, keeps the damaged file and says so. It now keeps a copy for each of the last three days used. [Details](DECISIONS.md#adr-078--set-a-damaged-library-aside-and-restore-the-last-daily-copy--accepted-2027-01-02).
- When the library cannot be opened for another reason, such as a full disk, a message explains it instead of a crash.

## 2027-01-02 · 0.3.0-rc.3 on Apple Silicon

- Package the integrated viewer and staged key-lock handoff for [local listening and hardware tests](RELEASE-CANDIDATE.md). Verify the local disk, installation and Apple Development signature. Keep the previous candidates and public downloads unchanged.

## 2027-01-02 · Physical audio and viewer QA

- Feed the live analyzer output to the offscreen Metal workload and record host-time discontinuities separately from elapsed render deadlines.
- Add an opt-in [Komplete test](QUALITY.md#physical-komplete-periods) with identity, period and restoration checks, a viewer control and up to two background mixes. Keep app settings and the shipping audio callback unchanged.

## 2027-01-02 · Key lock at 128 frames (development after RC2)

- Divide pre-roll on eligible tempo changes from 1×. Keep both deck clocks moving and preserve the full spectral window. Include same-rate dry audio in the stem sum before resampling.
- Test rejoining the full pitch signal, interruptions and immediate starts. Include both stages in offline start peaks and allow synthetic source and stem rates in silent CoreAudio runs.
- Record [128-frame results with concurrent Metal](AUDIO-TIMING.md#key-lock-at-128-frames) separately from physical driver periods.

## 2027-01-01 · Viewer transitions and audio load (development after RC2)

- Animate destinations on the Mac display clock. Start interrupted transitions from the current rectangle, follow clipping and honor reduced motion. Hold backing dimensions steady during movement on Metal and Canvas.
- Limit Metal submissions, lower rendering cost under audio or GPU pressure and suspend analysis when drawing stops. Spread capture writes over the incoming audio and read compact meters.
- Exercise [silent CoreAudio with offscreen transitions](AUDIO-TIMING.md#viewer-under-load), including synthetic stems, effects and simultaneous key-lock changes.

## 2027-01-01 · Integrated viewer (development after RC2)

- Embed one Metal surface in the Mac player. Move it between Player, Mini, the Mix header and the expanded content area. Keep the scene alive and fix hook ordering when switching to Mini.
- Add Anemone, Trefoil and Aurora, bass-weighted pulses, style-aware colors, persistent controls, scene rotation, shortcuts and direct playback. Provide reduced Canvas scenes on other hosts.
- Test the native pipelines offscreen, geometry and clipping, shortcut conflicts, bounded updates, audio envelopes and native command validation. Keep the RC2 disk available for comparison.

## 2027-01-01 · 0.3.0-rc.2 · Key lock under load (unreleased)

- Use a 19 ms analysis hop and resample selected stems together for pitched playback. Keep simultaneous deck starts, the existing analysis window, pre-roll, bypass and fades.
- Test start level, pitch and transposition over six tones, kick timing, and fractional stem reads across sample rates. Add [mixed-rate comparisons and silent sub-block timing](AUDIO-TIMING.md#small-buffer-optimization) without changing device settings.
- Explain how to respond to dropouts in the Audio pane at 128 or 256 frames. Automatic remains the default. Keep RC1 as the comparison build.

## 2027-01-01 · 0.3.0-rc.1 for local Mac testing (unreleased)

- Consolidated the [seven sessions and hardware checks](RELEASE-CANDIDATE.md). Mac 0.2.0 and Windows 0.2.0.8 remain the public downloads.
- Added a local candidate workflow with a signed app marker, read-only disk comparison, lockfile hashes and SHA-256 checksums. Check all bundle files for local paths and compare the architectures of the player, installer and agent. Include new untracked files in the signing decision.
- Compare the four buffer sizes from Settings offline with a common start interval. The driver keeps its own settings.

## 2027-01-01 · Prepared live stems and rekordbox XML import (unreleased)

- In Mix, load a completed four-part separation into either deck. Toggle drums, bass, other and vocals independently, or return to the original recording. Preserve source time across seeks and loops. Charge all PCM to the shared budget.
- Crossfade pitched stem changes at the current position. The [offline mute test](AUDIO-TIMING.md#session-7-prepared-stems) fell from 124.3 ms to 11.4 ms at 48 kHz with key lock active.
- Import metadata and playlists from a user-selected rekordbox XML for existing tracks. Skip unknown files, preserve edits and roll back on database failure. See [limits and tests](QUALITY.md#stems-and-rekordbox).

## 2027-01-01 · nüün and the Windows controller agent (unreleased)

- Browse supported single audio files from a nüün project in the player library. Add a reference or recover a missing track with a verified match. Keep unavailable files disabled and leave the catalog and originals untouched.
- Build the pinned controller agent and include its notices in the Windows MSIX pipeline. Publish the installed package, accept hidden activation and use the shared controller client with direct MIDI fallback.
- Retry failed agent checks in the background and keep a bounded local log of times and reasons. See [session 6 evidence](QUALITY.md#suite-integration) for the remaining Windows and device checks.

## 2027-01-01 · DJ grid analysis (unreleased)

- Improve half-time, double-time and triplet decisions, beat phase and the first beat of a 4/4 bar on new analyses. Keep current grids on ordinary loads. Reject stale analysis writes after a correction or relink.
- Compare the shared and refined detectors in [one read-only pass](QUALITY.md#dj-grid-comparison). Correct the phase measurement for slower estimates and report losses on the same tracks.

## 2027-01-01 · DJ controls and sound checks (unreleased)

- Default pad keys now follow the [visible Mix panel](CONTROLS.md#default-keyboard). Jog and pad gestures track the initiating pointer. Master effects and sample targets have distinct hints.
- Added MIDI action feedback and [held control recovery](MIDI.md#held-controls-and-feedback) for port loss, page changes and backpressure. Returning to Player cancels held Build Up and Ducking.
- Added the [jog measurement tool](MIDI.md#measure-a-ddj-sb-jog) and [session 5 checks](QUALITY.md#controllers-and-sound) for routing, sync, MIDI and analysis. Physical verification is still open.

## 2027-01-01 · Playlist order and Mac media commands (unreleased)

- [Reorder local playlists](CONTROLS.md#playlist-order), undo the last move or save a column sort. Filtered changes keep other tracks in place. Saved order, playback queue and original files remain independent.
- Added [media key and Now Playing support](CONTROLS.md#mac-media-keys) for Player on macOS, including queue navigation, pause-preserving skips and seeking. A restored pause does not claim the media keys. Mix releases them.

## 2027-01-01 · Paused restart and editable queue (unreleased)

- Save confirmed A/B positions, ordinary loops and Player queue progress in SQLite. Reload registered tracks paused. Keep unavailable bookmarks and report missing files. The [restart rules](ARCHITECTURE.md#paused-restart) are independent of live device replacement.
- [Edit upcoming tracks](CONTROLS.md#resume-and-edit-the-queue), shuffle, change repeat or clear the active queue. Previous and next in Player and mini follow the queue. Old edits and late prefetch results cannot change a newer order.

## 2027-01-01 · Key lock optimization (unreleased)

- Apple Silicon builds use Signalsmith’s Accelerate FFT backend. Voices run their first transform before streaming. Matching-rate reads share interpolation work across frames. Both decks can still change rate in the same block.
- Added simultaneous-start and sample-equivalence tests, extended allocator coverage and added repeated and staggered comparisons to `render_probe`. [Recorded timings](AUDIO-TIMING.md) distinguish scheduled CPU time, elapsed time and silent CoreAudio callbacks.

## 2027-01-01 · Output recovery and playback queue (unreleased)

- A rejected device or buffer leaves the working output, queue position, repeat and prefetched track intact. Successful replacement restores acknowledged decks and samples paused, retaining regular loops and mixer state. Use Settings → Audio and press Play when ready.
- The player detects stalled audio, limits driver waits and keeps failed streams silent. Mac output selection resolves the default device at open. Queue transitions wait for the matching load ticket.
- Pinned the shared loudness fixtures from core `1b9bc8d` and added stereo adapter coverage. The render probe reports deadline misses and Mac thread CPU time offline. Its optional CoreAudio mode renders six synthetic sources into scratch memory and outputs silence. Hardware validation remains open.

## 2027-01-01 · Installer validation (unreleased)

- Pinned core `1b9bc8d` for Windows setup focus changes during audio. The MSVC library tests now request Tauri's Common Controls resource. Scoped controller and registration code by platform, corrected the Windows path expectation and extended the timeout only for the full contrast matrix. Native Windows verification remains open.
- Mac packaging remaps local build paths. `bun run installer:mac:check` checks a built or mounted app without launching it. Added the suite's search aliases. The local installer checks again for a running player immediately before replacement and requests indexing of the installed copy.

## 2027-01-01 · Planning and documentation

[Status](STATUS.md) now separates public downloads, local builds and open checks. The [roadmap](ROADMAP.md) orders installer validation, audio recovery, everyday listening, DJ hardware, shared services and advanced mixing. The [2026 verification archive](STATUS-2026.md) keeps the session notes and measurements with a private link removed. This review changes no application behavior, core pin or published package.

## Unreleased · Windows installer

Switch between Spanish and English during setup. The label stays steady while the engraved text spins with the record. Open curado draws the grooves inward and dissolves the window with the closing sound.

## Unreleased · Mac installer

Choosing “Open curado” now explicitly starts the installed player even if macOS passes along the installer’s destination folder. This prevents a second installation prompt.

The installer now offers to update an older copy, reinstall the same version or open a newer copy already on the Mac. The final button reads “Open curado” or “Abrir curado”.

The turntable now keeps the main button on the lower right console, next to the ES and EN controls. Switch languages without starting over. The text stays in the middle while the letters around the record follow your hand. The record gains speed throughout the installation. When you open curado, the turntable dissolves into pixels in time with the final sound.

## 2026-12-29 · curado for Windows carries the notices it lacked

curado does not change. The Windows download now says that it carries parts of a
Microsoft component and under which terms, in the installer's details and in its
`licenses` folder, together with the notices of everything the installer is made
with. The installer comes from the suite's current core. If curado is installed and
works, there is no need to install it again.

## 2026-12-25 · curado on Windows installs from a turntable

curado for Windows has a new installer: a window shaped like a turntable, with
music and two styles, in a single file. If curado is open, it waits for you to
close it. If you have the earlier version, it replaces it, so only one stays. Your library stays where it was and both use the same one. It needs
Windows 11, and it is much larger than the previous installer.

## 2026-12-24 · curado on Windows needs nothing else installed

On Windows, curado no longer depends on a Microsoft component that some PCs do
not have, so it should open right after installing. The installer's labels and
titles are no longer cut. It was installed, played and reinstalled on a real PC
for the first time, and the library stayed as it was.

## 0.2.0 · 2026-12-23 · A download for the Mac

curado for Mac now has its own disk image, and it opens as a turntable: drag
curado onto the record and it is installed. The app inside carries the licenses
of everything it is made with, in `licenses/THIRD-PARTY.txt`.

## 2026-12-22 · The suite's features, offered once

On a Mac, curado now carries the small nu9ve service that all the suite's apps
share. If your Mac does not have it, curado asks once whether to activate it and
says what it enables, what it installs and what macOS may ask. Nothing is
installed unless you press «Activar», and «Ahora no» is remembered; you can still
activate it from Settings → MIDI. If you already have it, there is no question,
and curado keeps it up to date. The pinned core moves to 74d2f59.

## 2026-12-15 · MIDI mappings saved by command

Your saved and learned MIDI mappings are now stored by command name, the same
way the DDJ-SB preset is. curado converts them the next time it starts, after
keeping a copy of how they were. Nothing is lost: a mapping curado cannot
convert stays in the list as unavailable, with the reason, and learning that
control again replaces it.

## 2026-12-15 · Playlists from the suite page

The nu9ve agent's suite page can now play one of your playlists in curado, in
order or shuffled, from a button on the controller. If curado is closed, the
agent opens it in the background without showing its window, and it starts
playing; open the window from the tray or the Dock. The playlist is named by
its title in the suite page's configuration, and it plays in Player mode.

## 2026-12-15 · Any controller does something

A controller curado has no preset for now works as soon as you choose it: a
fader bank like the nanoKONTROL2 mixes both decks, a keyboard like the MPK mini
plays the samples from its pads, a pad grid like the APC mini plays, cues and
loads from its pads with its faders on the mixer, and an unknown device gets
crossfader, headphones and play buttons as you touch its controls. Whatever
you learn on top wins. On a Mac with the nu9ve agent, the agent opens these
devices for curado; without it, curado does it itself. The DDJ-SB and the
Launchpad keep their own layouts.

## 2026-12-14 · Orange on the suite page

curado now shows in orange on the nu9ve agent's suite page, first in the left
column of the Launchpad, as the suite gave every app its own color. The pinned
core moves to 3f04861.

## 2026-12-14 · The suite page can open curado

When it starts from your Applications folder, curado now tells the suite it is
installed, with red as its color. The nu9ve agent's suite page on a controller
can then show a red button that opens curado even when it is closed.

## 2026-12-14 · nu9ve/core pinned at dd35815

The core now starts its history again in a single commit; curado pins it. The
copy brings device classes and default mappings for MIDI controllers, the
suite page and hidden apps in the controller agent's contract, and three more
controller profiles. Nothing changes in curado yet.

## 2026-12-08 · Several touch effects at once, and Click shows them on the RX3

Hold two or more Trigger FX at once and they all sound, on the screen and on
the Launchpad: each stops when you let go of its own pad. While Click is held
on the Launchpad, the RX3 pads switch to Trigger FX, lit as they play, and go
back to cues (or whatever was there) when you let go. Shift on a roll pad
rolls a quarter as long. curado reopens on the view and playlist you left,
device memories included, and Shift with Up or Down steps through the
playlists of the memory you are in instead of the local ones.

## 2026-12-08 · Browse the library from the Launchpad

A new Launchpad page, **Biblioteca**, picks playlists from its top two rows
and shows 32 tracks of the list as pads colored by how they fit what is
playing on the master deck: green for key and tempo, yellow for one of them,
red for neither. Press one to select it, then load it to A or B, with or
without sync. From any page, Shift with Up or Down changes playlist, and
Click with them moves ten tracks.

## 2026-12-08 · Effects you can see and tell apart

Each deck's detailed waveform now shows what is sounding on its channel
besides the track: the touch effect, FX 1–3 and the Beat FX, wherever they
were started, and the Trigger FX pads light when the Launchpad plays them.
On the Launchpad, Click with the first row of cues plays ECHO, TRANS, STUTTER
and RECYCLER, and each stops as soon as you let go of Click or the pad.
Stutter now stutters, four quick hits per beat division, and Recycler cuts
shorter pieces, more of them backward and some at half speed. The MIDI tab
shows the Shift, Click or Delete layer while you hold it on the Launchpad;
hover over those keys in the map to peek, click to pin.

## 2026-12-08 · A roll that carries on, and a waveform in two halves

Each deck has a **ROLL ▸ / ROLL ↺** button next to SLIP and REV. With ▸, the
default, a roll lets the track move on underneath and returns to where it
would be when you let go; with ↺, letting go carries on from what was
repeating. While a roll or a slip loop plays something else, the detailed
waveform splits: the top half is what you hear, the bottom half is the track's
real time, the place it goes back to. On the Launchpad, Click with the first
row of cues now plays the touch effects on the channel's own touch unit, so
they no longer change its Beat FX.

## 2026-12-08 · Three effects per channel, and touch effects of their own

Each channel now has three more effects, **FX 1, 2 and 3**, that can be on at
the same time as the filter and the Beat FX, with one knob for how much and
one division, as on the DDJ-SB. Its three FX buttons now switch them, and its
FX knob is their level. Trigger FX pads, the STUTTER, RECYCLE, GATE and PITCH
surfaces and Echo Out play on a touch unit of their own, so they never change
the channel's Beat FX: there is nothing to give back when you let go. The
master has a touch unit too. Effects that are off and silent stop costing
CPU after a few seconds.

## 2026-12-08 · The Launchpad through the nu9ve agent, and your own grid

When nüün or Stalker are open, the nu9ve agent owns the Launchpad, and curado
now goes through it instead of drawing on it at the same time: curado hands
the agent the page shown and gets the presses back. Without the agent, curado
opens the Launchpad itself, as before. Settings → MIDI → Grid says who drives
it and can write curado's grid as your own file next to the suite's maps,
where its colors, actions and pages can be edited; curado reads changes
without a restart. The pads need the agent 0.6.1. The EQ now runs low to high,
left to right, on the Deck and EQ pages.

## 2026-12-08 · nu9ve/core pinned at da1c0f5

The pinned core brings the client for the suite's controller agent, the life
of a controller with and without the agent, and the newer stems worker.

## 2026-12-08 · Click as a second Shift on the Launchpad

Click (left side, second button) is now a second Shift. With it, the first row
of hot cues holds a beat effect while you press, and the second row plays
samples. Shift on a hot cue saves the loop that is playing there, and a press
on an empty hot cue saves it. Shift also moves the loop, exits or re-enters
it, jumps 16 beats, resets the tempo and fine-tunes the mixing columns.
Quitting curado now leaves the Launchpad dark reliably.

## 2026-12-08 · Kills and filter that come and go

On the Launchpad's Deck page, a kill pad cuts its band and pressing it again
brings the band back to 0 dB; the cyan pad sweeps the filter and brings it
back. With Shift each press raises the band or the filter a little, with
Delete it lowers it.

## 2026-12-08 · See the Launchpad on screen

A new **midi** tab in the side panel shows the Launchpad's current page as it
lights up, the pages in their colors, what each pad does when you point at
it, and what each color means. The knobs, faders and keys the current page
moves have a small dot of the same color. On the Launchpad, holding Shift
turns the loop pads yellow (they roll) and the cues white (they save); Delete
turns the cues red. The Deck page has roll ½ and roll 1 between the 4-beat
jumps, and SYNC, MASTER, KEY and SLIP each have their own color.

## 2026-12-08 · Every page on the Launchpad

With only the Launchpad, the Scene buttons on the right now open Deck,
Mezcla (volume, filter, trim and echo as columns of pads), EQ, FX and Sampler.
Top 5 and 6 switch curado between Player and Mix, Top 7 and 8 go to the
previous or next page. The columns light up to where each control is, and
pressing the lit pad of an EQ band or the filter again returns it to the
centre. Colors mean the same on every page: an empty hot cue is dim white,
IN green, OUT red, the 4-beat jumps purple. Alone, the Deck page has three
kill pads (HI, MID, LOW, press again to bring the band back) and one that
returns the filter to the centre; roll is Shift on the loop pads. Quitting
curado, or stopping it from the terminal, now turns the Launchpad off. If the nu9ve agent is
running (with nüün or Stalker), it takes the Launchpad too: quit them, or turn
the grid off in Settings → MIDI → Grid. See ADR-050.

## 2026-12-08 · The Launchpad Pro plays curado

With a Launchpad Pro plugged in, curado drives it by itself next to your
MIDI controller: the left half is deck A, the right half deck B, with hot
cues, loops, roll, beat jumps, sync and transport, and the bottom row as the
crossfader. Color says the section and brightness what is on. With the
DDJ-SB connected too, the Launchpad leaves the mix and transport to it and
gives effects, tone and samples instead. Settings → MIDI → Grid shows it and
can leave it to another program. See ADR-050.

## 2026-12-08 · Stems with the suite's shared worker

Separating a track into stems now uses the worker nu9ve/core shares with the
other apps. The same models, the same results in your library; when it fails,
curado says why in its own words (not enough memory, a missing part of the
engine, a track it could not read). See ADR-049.

## 2026-12-08 · System notifications on the suite's shared queue

The notifications at the end of an import, a re-analysis or a stem
separation now go through the queue and the macOS support nu9ve/core shares
with the other apps. What you see and choose in Settings → Avisos is the same.
See ADR-048.

## 2026-12-08 · Tempo pickup from the suite

A tempo fader that does not match the deck's tempo still waits until you
reach it, now with the rule nu9ve/core shares with the other apps. The
controller behaves as before. See ADR-047.

## 2026-12-07 · The DDJ-SB preset in command names

The bundled DDJ-SB mapping now names each action by its stable command name,
with the deck as an argument, as the suite's controller maps do. The
controller behaves as before. See ADR-046.

## 2026-12-07 · Commands with stable names

Every action curado takes now has a name that will not change, such as
`deck.play_pause` with the deck as an argument, so controller maps and other
tools of the suite can refer to it. Nothing changes on screen. See ADR-045.

## 2026-12-07 · Long actions on the suite's shared rules

The progress of an import, a re-analysis or a stem separation now follows
the rules nu9ve/core shares with the other apps. Nothing changes on screen.
See ADR-044.

## 2026-12-07 · Core `a1453d6`

Pinned nu9ve/core at `a1453d6`: documentation in the shared contracts and a
clearer error from the icon generator when Pillow or fontTools is missing. No
change in the app. See [Status](STATUS.md).

## 2026-12-04 · System notifications at the end of a long action

On macOS, curado can tell you when an import, a re-analysis or a stem
separation ends while you are in another app, or when one fails. Turn it on in
**Configuración → Avisos**; macOS asks for permission once. Choose which ones,
the sound, and whether to hide the detail on the lock screen. A click opens
that action in curado. See ADR-043.

## 2026-12-04 · MIT or Apache-2.0

curado's code is now licensed under MIT or Apache-2.0, at your option. The
names and icons remain trademarks. See ADR-042 and [Licensing](LICENSING.md).

## 2026-12-04 · Core `5297277`

Pinned nu9ve/core at `5297277`, the first commit of its new public history.
The shared crates now carry the MIT or Apache-2.0 license; the contracts curado
follows are in force, with no new rule for it. No change in the app. See
[Status](STATUS.md).

## 2026-11-30 · Signed by team

Local macOS builds are signed with your Apple Development identity and a
requirement by team, with hardened runtime and only the camera entitlement, so
macOS stops asking for the camera after every build. The first launch asks once
more. See ADR-041 and [Status](STATUS.md).

## 2026-11-30 · Core `bc11c89` and the BeatBender icon

Pinned nu9ve/core at `bc11c89`. **The macOS app's icon changes** to the suite's
Bender icon for curado (BeatBender), generated while packaging from the pinned
generator and never committed. `nu9ve-midi` moves to 0.2.1 with no change in
behaviour for curado. See ADR-040 and [Status](STATUS.md).

## 2026-11-27 · Long actions in the title bar and the Dock

A chip in the title bar shows the percentage of running actions and opens the
large view. The Dock icon (taskbar on Windows) shows the same progress, and
bounces once when an action ends with the window in the background. Stem
separation now has a real percentage and ETA from Demucs' own progress. See
ADR-039 and [Status](STATUS.md).

## 2026-11-27 · Long actions with progress, shared state colors

Import, re-analysis and stem separation write `nu9ve-action/1` records, read
with `action_progress`. A floating panel shows one bar per action, the stage,
files, the file in hand, ETA, cancellation, and a closing with summary and
warnings; a row opens the large view with the log. **Import can now be
cancelled** between files. The shared `warning` and `info` roles join the
palette, and **danger and success change color slightly**: they now derive
from the suite's semantic colors. The Windows installer's danger color follows.
Pinned nu9ve/core at `bb3a16e`, adding the action contract and its examples.
Prettier now passes on `docs`. See ADR-039 and [Status](STATUS.md).

## 2026-11-27 · Suite catch-up

Pinned nu9ve/core at `6d1d85a`. Loudness is measured with `nu9ve-loudness`.
**Levels move by 0.04–0.3 LU** (the old meter read low), so auto gain can turn a
track down by up to about 0.3 dB more. Grid and key analysis come from
`nu9ve-music` (curado's own code, unchanged, `ANALYSIS_VERSION` 3). On macOS and
Linux the stems worker runs in a process group supervised by `nu9ve-jobs`.
`suite-theme.ts` reproduces every shared theme role. Option fine-tunes knobs,
sliders and waveform arrows, and Shift takes large steps. See ADR-038 and
[Status](STATUS.md).

## 2026-11-27 · CI by hand only

The three-OS `check.yml` workflow is added to the repository with a
`workflow_dispatch` trigger only, following the suite's manual CI rule.
Platforms and Sessions no longer say there is no workflow.

## 2026-11-22 · DDJ-SB view in Mix

Added the DDJ-SB surface with four pads per deck, deck-specific SHIFT,
shared transport, tempo and readable platter readouts, Browse and LOAD,
and a central two-channel mixer. A recognized controller suggests DDJ-SB,
while RX3 remains the default and layout changes preserve the native session.
Documented stock mappings and pending controls in [MIDI](MIDI.md#ddj-sb-v1-coverage).

## 2026-11-22 · Retro deck display and Camelot notation

The RX3 platter renders its elapsed clock, BPM and Camelot glyphs in the
bundled Jersey 15 with a deck-colored halo and a glass reflection. Mix deck
readouts put Camelot above the note by default. The Mix toolbar can swap the
two and remembers the choice.

## 2026-11-22 · RX3 platter balance

Reduced the elapsed clock and enlarged BPM and key in the RX3 platter. Cover
art fills the inner display again, with a translucent backing under the text.

## 2026-11-22 · Mix layout picker and jog readability

The Mix toolbar offers RX3, curado, Compact and Monitor during playback. A
connected DDJ-SB suggests Compact and every layout remains selectable. The RX3
jog readout has larger type and a darker center over cover art.

## 2026-11-22 · Tempo scale default, platter readouts and fader pickup

The detailed waveform follows tempo by default. The center of each platter
shows elapsed track time, playback BPM and the estimated sounding key.
Absolute MIDI tempo faders wait for a pickup crossing after a range or
target change, and the on-screen tempo fader drags from the current value.

## 2026-11-22 · DDJ-SB tempo range, loop pads and waveform scale

SHIFT + KEY LOCK and the console cycle one range per deck, and the stock
DDJ-SB faders follow it. A repeated auto-loop pad exits its loop. Loop markers,
a deck-colored three-band energy map and an optional playback-time scale are
available for waveforms. Detail tiles load on demand and Touch Preview guards
against late starts. See [Status](STATUS.md) and [MIDI](MIDI.md).

## 2026-11-22 · Adopt shared MIDI reader and DDJ-SB profile

Pinned `nu9ve-midi` v0.1.0 and the DDJ-SB v1 profile at core `1114e0244f49`.
curado keeps its 95 action mappings and filter defaults for the 125 physical
controls. Added regression coverage for LOAD, jog inputs, filter initialization
across output generations and Mix entry, and saved bindings and port selection.
The MIDI probe replay matches the original capture output. Built, signed and
installed the macOS bundle locally. Listening, jog calibration, physical
reconnection and identification of note 0x65 are still pending. See
[Status](STATUS-2026.md#shared-midi-adoption--2026-11-22) for the verification record.

## 2026-11-22 · Shared MIDI handoff prepared

Documented the extraction boundary, the CoreMIDI source fixture, the core
deliverable and the curado migration checks. The [handoff](SUITE.md#shared-midi-handoff)
keeps multi-app mapping profiles as a follow-up to the first adoption.

## 2026-11-22 · DDJ-SB and LPLBZ checked on macOS

CoreMIDI recognised the Pioneer and CoreAudio opened its four-channel stream.
The preset recognises Browse press (CH 7 note 0x41) from the Mac capture, and
the checked-in capture sample makes the MIDI integration tests reproducible.
Replay now measures its baseline from connection time. Native rekordbox
reading and temporary XML export passed on LPLBZ. Audio settings show the
active device and channels. MIDI preset defaults survive output replacement
and apply when Mix mode permits the action. The core pin moved to
`2d45333`. See [Status](STATUS.md), [Mac hardware checks](MIDI.md#macos-hardware-check)
and the [suite review](SUITE.md) for evidence and remaining work.

## 2026-11-17 · MIDI controllers explored, detected and preset

A controller curado knows maps itself and reconnects whenever it is plugged in; the Pioneer DDJ-SB is the first, from a capture of the real unit on Windows. Any other controller or keyboard can be explored (noise first, then one control at a time) and learned with its kind detected: 14-bit faders, relative jogs and encoders, buttons. Guided setup for DJ controllers and for keys or pads. Jogs scratch when touched and bend otherwise; browse and LOAD move the list. New crate `curado-midi` and `bun run midi:probe`. Lesson: the third-party map got the browse press wrong and both tempo faders on the unit move by themselves, so presets come from captures and faders go through a noise gate. See [MIDI](MIDI.md), [Status](STATUS.md) and [ADR-037](DECISIONS.md).

## 2026-11-16 · Durable XML export and contrast on raised surfaces

The rekordbox XML export writes through the pinned `nu9ve-fs` crate: the file and its folder are synced, and the two kinds of failure have their own messages ([ADR-035](DECISIONS.md)). Muted, accent, danger and success text keep 4.5:1 on raised, hover and input surfaces; selection tints keep text at 7:1, and deck B keeps 3:1 on the sheet ([ADR-036](DECISIONS.md)). The Windows installer art was regenerated from the new palette.

## 2026-11-16 · Suite theme vectors in TypeScript

The palette chooses pure black or white for text on accent fills, whichever has higher contrast. The theme tests match both shared accent roles in all 110 pinned cases and include all 11 fixture colors in the five-style contrast matrix. The Windows installer art still passes its byte-for-byte check.

## 2026-11-16 · Local links to the suite contracts

The [Windows suite notes](SUITE-WINDOWS.md) link to the pinned Windows, theme and interaction contracts and to the pinned theme vectors.

## 2026-11-16 · Suite contracts from nu9ve/core

The suite contracts curado follows (macOS app, Windows app, theme) and the shared theme vectors now come from `nu9ve/core` as a pinned copy in `vendor/nu9ve-core/`, checked with `bun run core:check`. No app behaviour changes.

## 2026-11-11 · A Windows installer with curado's identity

The Windows installer now looks and talks like curado: dark chrome, the record and its grooves in dither, Jersey 15, and Spanish or English with a light Mexican voice. A first install is two clicks, an update too, and it never closes curado for you. Added `/DEMO`, a fast compile check, `bun run windows:release`, tests for its contracts and the bundled fonts' license texts. Publisher is now nu9ve and Windows builds NSIS only. Lesson: Tauri's default installer force-closes a running app, silently in silent mode; and Modern UI never unsets the install page's abort header. Not seen on screen yet. See [The Windows installer](INSTALLER.md), [Status](STATUS.md) and [ADR-034](DECISIONS.md).

## 2026-11-06 · Stems on Windows

Tracks separate into stems on Windows with Demucs on PyTorch, set up by `scripts/setup-separation.ps1`. The worker no longer hangs on Windows, needs no torchcodec, keeps its model in curado's cache and opens no console window; cancelling ends it at once. Lesson: a thread blocked reading a synchronous pipe can freeze an unrelated DLL load on Windows. See [Status](STATUS.md) and [ADR-033](DECISIONS.md).

## 2026-11-06 · No output at launch, and Alt on Windows

Without any audio output at launch, curado now starts its engine by itself once one appears, refuses loads before decoding, and says what to do. Keyboard badges and help say Alt and Ctrl on Windows and Linux. Lesson: an installer started from an MSIX-packaged agent app is installed inside that app's package. See [Status](STATUS.md) and [ADR-033](DECISIONS.md).

## 2026-11-06 · First Windows build

curado builds, passes every automated check and packages on Windows 11 x64. Added Windows adapters for a drive's id and free space, a venv's Python for stems, LF line endings and the project's Prettier style in the repository, and [curado on Windows](WINDOWS.md) with install, feature and debugging detail. Lesson: compiling was never the gap; macOS tools called by path quietly returned nothing on Windows. See [Status](STATUS.md) and [ADR-033](DECISIONS.md).

## 2026-10-31 · A library of pieces, relink and stems

Tracks, loops and stems now share one library with tags and saved searches. Any piece can be marked as a sample, and the pads have a quick select with four banks. Files are recognized when moved, and duplicates are not added. Tracks separate into stems with Demucs, optionally, under a space limit. See [Status](STATUS.md) and [ADR-032](DECISIONS.md).

## 2026-10-31 · Stutter, Recycler and three-way camera control

Added **STUTTER** and **RECYCLER** Beat FX, four more XY surfaces, a hand's nearness as a third axis, and **TODO**, which tracks hands and face at once so each hand and the face drive a separate effect. See [Status](STATUS.md) and [ADR-031](DECISIONS.md).

## 2026-10-31 · Loop cues, Trigger FX, mixer keys and keys in color

Added a third row of pad modes with **LOOP CUE** and **TRIGGER FX**, the mixer under Option with arrows, and each deck's key in color on the screen with the semitones to the other deck, ready to press. Held pads can no longer stay stuck. See [Status](STATUS.md) and [ADR-030](DECISIONS.md).

## 2026-10-31 · List keys fixed and sorting by column

Fixed a regression from the keyboard work below: after clicking a row, arrows only scrolled the list and Shift with an arrow loaded nothing. Lists now sort by any column, upward, downward or back to their own order, with the keys following what is shown. See [Status](STATUS.md).

## 2026-10-31 · Keyboard during drags, auto loop and a new README

Keys now work while dragging a control and right after touching one, in combination too. Added **AUTO LOOP** for each deck with lengths from 1/4 to 32 beats, on `B` and `N`. Moved the load section off deck 2's IN and OUT. Rewrote both READMEs with new pictures made from invented tracks. See [Status](STATUS.md) and [ADR-029](DECISIONS.md).

## 2026-10-31 · Covers, haptics and camera over the XY

Track lists and platters show covers, from rekordbox's own pictures on a USB or the file's, with a dithered pattern otherwise. Controls tap on a Force Touch trackpad according to their kind, pressing harder moves them more finely, and **XY** shows the camera faintly inside each surface, each hand owning its half. See [Status](STATUS.md) and [ADR-028](DECISIONS.md).

## 2026-10-30 · Press fix and camera tracking

Fixed console controls jumping when pressed. Added optional hand and face tracking for the XY surfaces, off by default, in a helper process that is killed whenever it is not in view. See [Status](STATUS.md) and ADR-027. Lesson: two features using one CSS property fight silently, and only a person clicking it noticed.

## 2026-10-30 · Keyboard scheme, Release FX, X-Pad, Touch Preview and panels

Redid the keyboard by hand and modifier with badges on the console, arrows through any list and Space for the whole mix. Added Release FX, X-Pad, Touch Preview on a cue bus, estimated sections and panels above the console. See [Status](STATUS.md) and ADR-026. Lesson: a Space key is only global if a clicked button does not keep it, which the check for visible focus now handles.

## 2026-10-30 · Console as an RX3, measured key, tempo maps and damaged files

Rebuilt **cabina** from the official RX3 diagram with always-present, playable platters. Completed the 14 Beat FX, added MIDI toggles, the new controls in the classic view, cues at 0:00, a 60 Hz position stream, beat maps and decode limits with fuzzing. The key now always answers and agrees more with rekordbox. See [Status](STATUS.md), ADR-024 and ADR-025. Lessons: a maintainer's eye catches what tests cannot, because a console that fit and worked was still the wrong console; and measuring stops bad ideas, because a tempo detector that passed its tests fired on nearly half of a real library, and a phase change that looked better on tuning data did nothing on the rest.

## 2026-10-30 · Fixed mixing screen and channel effects

Mix became a fixed screen with the console on the left, a collapsible side panel with library, tools and keyboard, and a compact sidebar rail. Added per-channel Sound Color FX, Beat FX on CH 1, CH 2 and master, trim, beat loop, beat jump and roll pads, slip, reverse, scratch, vinyl brake, eight samples and auto gain. Replaced the EQ with Linkwitz-Riley isolators, filters with 24 dB slopes and linear interpolation with windowed sinc. See [Status](STATUS.md), ADR-022 and ADR-023. Lessons: an existing test protected what mattered, because attack tests caught that even a flat crossover smears a kick, which led to bypassing it when centered; and a measurement needs its control case, because 40 ms spikes that looked like the effects also appeared with none.

## 2026-10-30 · Export to rekordbox.xml

Added **To rekordbox** in the library: a `rekordbox.xml` with cues, loops, hand-corrected grids and keys and curado's playlists, written only to a file chosen in a native dialog. Tracks with nothing to say are left out, unknown fields are omitted, and USB tracks are relocated to their original when exactly one file matches by name and size. Colors and labels no longer follow a cue that moved. Not yet imported into rekordbox. See [Status](STATUS.md) and ADR-021. Lesson: measuring early changed the risk, because only 77 of 2,802 USB tracks have a certain original in the places searched here.

## 2026-10-30 · Connected drives and rekordbox USB

Connected drives appear in the sidebar. A rekordbox USB shows its playlists, and its tracks load with their grids, keys and hot cues; any drive can be browsed for audio. Read only: edits stay in curado. The engine now has eight hot cues that can be loops. See [Status](STATUS.md) and ADR-020. Lesson: real data corrects assumptions, because the maintainer's own cues showed rekordbox's bar numbers were reliable and curado's bars better than earlier agreement figures suggested.

## 2026-10-30 · Long tracks and real-time key lock

Raised the per-track limit from 96 MiB to about 90 minutes under a shared 3 GiB limit, kept in RAM rather than streamed after measuring track lengths and decode speed. Moved key lock into the callback, so tempo and key apply at once and the offline preparation worker is gone. Fixed a crash in the echo that predates this work. See [Status](STATUS.md) and ADR-019. Lessons: a plan is a hypothesis, because streaming looked necessary until decoding an hour took five seconds; and a test double can hide what it tests, because the first allocator hook crashed from its own thread-local access and could have passed without measuring anything.

## 2026-10-30 · Whole-track beat analysis

Replaced the 90-second estimate with three-band onsets, epoch-folded tempo over the whole track, a grid placed just before the real attack, bars and first-sound detection. Added bar lines, **compás aquí** and `bun run music:eval`, which compares with stored rekordbox grids. On tracks not used for tuning, BPM within ±0.02 went from 14.1 % to 61.0 % and phase within 5 ms from 4.4 % to 40.4 %. Bars barely changed. See [Status](STATUS.md) and ADR-018. Lessons: measure the premise before fixing it, because trimming MP3 delay looked like the correction and moved grids away from rekordbox; and a test tolerance is not evidence, because synthetic kicks passed while real tracks did not.

## 2026-10-30 · Clean transport and limiter

Audited the engine and fixed the transport and output findings. Loop boundaries, jumps, pause and PCM swaps crossfade through a second read voice, and cues and play pre-roll 3 ms so their attack stays at full gain. Quantize uses the nearest beat when saving and never moves a saved cue; sync takes the short way to the master's beat, nudge works while synced and a paused follower keeps its position. A −1 dBTP look-ahead true-peak limiter replaces the ±0.98 clamp, with a LIM lamp in both mix layouts. Adds 3 ms to cue and play attacks and 1.6 ms of output latency at 48 kHz. Measured, not yet listened to; see [Status](STATUS.md) and ADR-017. Lesson: the old ±20 ms grid test tolerance hid a 13–25 ms bias, so tolerances need to reflect what is audible.

## 2026-10-29 · Shared console pads and keyboard map

Each console deck can switch its existing performance pad surface between its three hot cues and curado's four shared sample slots. Empty sample pads load the selected library track; Shift-click replaces a loaded sample. Pad modes are temporary frontend state and do not alter transport or shortcuts. Moved the reactive keyboard map into deck B with pointed/last-action descriptions. Hardware pad modes and extra cues remain pending; visual, interaction and listening review remain pending.

## 2026-10-29 · Integrated deck controls

Moved the curado effects, musical controls, linked transport and sample bank from the detached side/below panels into the console chassis below the relevant deck pads, following the maintainer's screenshots. Collapsed the keyboard map and full mixer in console view to avoid an oversized section below. Existing action and audio contracts are unchanged; visual and interaction review remain pending.

## 2026-10-29 · Console side controls

Responded to the maintainer's screenshot showing unused space around the fitted console. Per-deck curado filters, echo and musical controls, linked transport and the existing sample bank now occupy side rails in wide views and reflow below the console at smaller widths; the full mixer remains expandable. Existing native actions and pending hardware functions are unchanged. Visual and interaction review remain pending.

## 2026-10-29 · Console viewport fitting

Responded to maintainer screenshots showing clipped console controls and empty stretched decks. Fixed the hardware surface proportions, positioned the pads below the jogs rather than at the stretched bottom, corrected the master meter height, and fit the surface to the available sheet size with a minimum scale and scrolling fallback. No audio actions or DSP changed. Visual and pointer interaction verification remain pending.

## 2026-10-29 · RX3-inspired console refinement

Replaced the first console arrangement with a dedicated CSS-drawn dark hardware surface: central screen, channel strips and FX sections, side jogs, transport and eight pads per deck. Existing functionality uses the native action contract; unimplemented controls remain visibly dimmed and accessibly labelled as coming soon. Curado's filters, echo and musical controls remain available in an expandable section. This is not a photograph, exact replica or new DSP. Visual, listening and hardware review remain pending.

## 2026-10-29 · Reactive Metal scenes

Added a faceted gateway with particles, circular waveform/spectrum and depth-tested low-poly spectral city. Added temporary scene, glow, sensitivity, speed and color controls; hide/restore, fullscreen and spring camera interactions. A bounded on-demand master capture feeds a worker-side 2,048-point FFT and smoothed 24-bin spectrum; no FFT or allocation runs in the callback. Updated both READMEs and architecture. See STATUS for validation and limits.

## 2026-10-29 · Alternate console view

Added a locally persisted curado/console layout selector in Mix. The console uses the existing deck, mixer, waveform and action contracts in an all-in-one-inspired surface, preserving theme colors and horizontally scrolling at narrow widths. No engine or DSP behavior changed. MIXER-VIEWS records the visual limits and a dedicated audio, routing and player-function backlog; visual and listening review remain pending.

## 2026-10-29 · Mixer view research

Reviewed the current mixer, deck, audio and input contracts against the XDJ-RX3, DJM-750MK2, DJM-A9 and CDJ-3000X. Added a proposed two-deck console direction and a source-linked capability gap matrix in MIXER-VIEWS. This is research and documentation only; no mixer implementation, app launch, visual or listening test.

## 2026-10-29 · Metal visual variations

Added selectable orbit, tunnel and waveform-ribbon scenes alongside the existing terrain, with accent-based gradients and adjustable procedural glow. The native helper retains its bounded 30 FPS and audio snapshot boundary; controls are temporary and the integrated canvas is unchanged. No FFT or spectrum analysis was added. Compilation and validation details, including remaining visual checks, are recorded in STATUS.

## 2026-10-29 · English UI in progress

Added a persisted frontend language preference, Spanish fallback, initial English translations for major UI and action help, and corrected outdated audio settings copy. English remains explicitly marked in progress: native messages/menus and other strings still need coverage. A browser preview verified switching and persistence; native demo mix and Metal viewer captures were added, plus an English settings browser preview. No listening test; full screenshot and localization review remains pending.

## 2026-10-29 · Interface review and README navigation

- Added matching English and Spanish maps of the app's main views and clarified the behavior of SYNC, analysis and web audio.
- Inspected the installed native interface with explicit user authorization. No listening test or new screenshot; the live session and its library were left unchanged.
- Recorded the localization scope and outdated audio-settings text in STATUS. English UI support remains unimplemented.

## 2026-10-26 · English docs and a bilingual welcome

Reworked the public README around listening/mixing/first use, with reciprocal English/Spanish links, the user's development mixer capture and nu9ve.xyz credit. Added SETUP with agent prompts, prerequisite checks, installation/update steps, platform distinctions and troubleshooting. Translated technical docs and AGENTS into English while retaining Spanish maintainer communication and existing UI labels. Documentation-only work is explicitly exempt from rebuilding/reinstalling an unchanged app; required checks still apply.

Added LICENSING: MIT recommendation for commercial-fork freedom, free/donation/paid distribution options, Apache/MPL/GPL comparison and unresolved owner/contribution/brand/dependency obligations. No project license, metadata grant, price or payment setup applied. Existing dependency notices are not a complete distribution audit. Format scripts include README.es.md; 73 local links/images checked. Evidence in STATUS; no new app launch or visual/audio test.

## 2026-10-26 · Radio inside the main window

Replaced external service windows with a child WebView integrated in radio/web. React reserves/updates area for layout/scroll/resize; Rust validates bounds. Leaving, mini or service switch closes it/stops web audio. Settings/playlist dialogs hide temporarily without stopping. Serialized operations avoid recreation after teardown/switch races.

Same Tauri 2.12.5, new unstable feature for add_child (ADR-012). Capability selects only main WebView, not whole window. Tray/single-instance query Window to work with children. Isolation/navigation policy and separate audio retained; no HTML iframe/local CSP change. Bounds/permissions/child/main recovery contracts tested; actual visual/remote playback unverified. STATUS records evidence.

## 2026-10-26 · fractos radio and isolated web explorer

Owner confirmed fractos uses YouTube/SoundCloud iframes. Initial radio/web launcher opened separate reusable windows with explicit close-to-stop; UI/help explained independent audio outside decks/master/FX/sync/panic. No media-source integration/fractos modification. This external-window approach was superseded by the integrated browser above.

HTTPS exact-host policy, incognito, no popups/downloads; close-to-tray main-only. AppManifest explicitly registered 26 commands, main-only ACL plus handler label rejection. Contracts compare registry/handler/capability and URL policy. CSP/core/native audio unchanged, no new dependency. No app launch or remote playback/login test; evidence/limits in STATUS.

## 2026-10-26 · BPM/key, quantize, sync, FX and local installation

Offline `music.rs` analyzes ≤90 s: attack/autocorrelation/refinement BPM/offset and FFT/chroma/profiles major/minor key. Versioned per-ID settings, no schema change, save on import/load, editable/reanalyzable. Library letter/Camelot BPM/key; decks add master/sync/tempo/default-Q/beat loops/transpose/key lock/key sync/grid-key editor.

Renderer retains clock: beat-boundary loops, tempo/phase following and SYNC+Q follower cue at next beat. Context/panic cancel waiting cues. Signalsmith Stretch 0.1.3 MIT worker prepares pitch, no callback FFT/C++/allocation, preserves frames/compensates latency. Coalesced requests, stale cancellation and ticket/revision validation; block-end ack also for rejection. Old audio/transport continue until result applies; explicit errors/retry.

Mixer adds independent HP and beat echo with delay interpolation/sample-rate smoothing/denormal cleanup, eight-second preallocated delay. EQ/ceiling remain basic, not mastering DSP.

`desktop:install`: default build, per-user destination, identity/signature/hash verification, staging/rollback, LaunchServices, no automatic launch/quit. AGENTS/docs updated, MIT notices bundled, exact dependency rationale ADR-014, install ADR-015. At that session: 22 TS/38 Rust tests and callback/music probes; no physical audio/visual/real-corpus certification. Streaming/global memory remain structural priorities.

## 2026-10-26 · Context help and reliable A/B transport

Requested fixed expandable hints and diagnosis of silent B on rapid cues. Screenshot showed B paused. Two regressions reproduced old `Cue` seeking without starting after pause/EOF. Changed to atomic jump+play per slot without interrupting other deck. Seek/nudge preserve pause; out-of-loop jumps disable loop.

Linked A+B play/pause/cue actions use one queue entry/mixer buttons, without BPM/sample/gain/master changes. Deck transport/routing diagnostics and 0:00 initial cue labels; keyboard-accessible detailed waveform.

Queue uses atomic load+play and single-trigger repeat-one; revision-tagged prefetch ignores stale errors/results and bounds failed-file retries. `ContextHelp` delegates hover/focus, exact identifiers/current remaps and fallback labels. Deck/theme tone, reserved footer expansion/notice relocation; help Escape closes without panic. No new dependencies/permissions.

Tests: EOF cue, independent L/R retriggers at 44.1/48/96 kHz, samples/transport/shared PCM, loops/queue bounds/allocator; TS exact cues/mappings/diagnostics/disclosure markup. No app launch/Computer Use/physical audio. Five major deliveries still open, later musical foundation recorded separately.

## 2026-10-25 · Base 0.1

Started from empty directory: independent Rust audio workspace, Tauri 2 shell, React/Vite/Bun UI. Symphonia/CPAL, six slots (two decks/four samples), basic DSP, validated controls/bounded queues, worker reclamation, parameter smoothing/manual transport transitions.

SQLite versioned/transactional schema, referenced library, favorites/playlists, validated import, remappable keys, MIDI Learn, tray, manual device recovery, native playback queue; 30 FPS integrated visual and AppKit/MetalKit helper with reduced telemetry.

Lessons: Bun/Rust/Xcode enabled small local ARM64 bundle; chosen CPAL baseline does not imply native PipeWire/ASIO/JACK. Services need explicit lock order; snapshots release output before MIDI/queue. Never free last PCM reference in callback. Streaming/global memory next. Session evidence in [Status](STATUS.md); release requirements in [Quality](QUALITY.md).

### Coral, themes and native integration

Exact `#d66154`, light/dark/system, neutral/tonal/high-contrast, presets/hex/HSV. Semantic tokens, adaptive contrast, initial cache/versioned SQLite; Canvas/Metal share accent. Geometric icon regeneration. macOS Overlay/hidden title keeps native controls.

Shared atomic track cues/worker autosave, load-ack tickets, visible queue repeat and native persisted UI/keyboard/MIDI mode policy. v1→v2 preserves references/prevents ID reuse. Swift module cache moved into OUT_DIR for reproducible builds independent of global caches.

User stopped visual testing; later changes verified by code/build/tests. Contrast/window flags are not visual review. Bundle resource seal/ad hoc signing fixed while respecting configured identities. Desktop crate emits only rlib, avoiding huge static artifacts that exhausted disk. Final tests/probes in STATUS.

## 2026-10-25 · Redesign, three-band waveforms and coordination

User requested performance/coordination/style/usability review. Lowercase **curado** branding.

Engine/services: new decoding-pass `analysis.rs` produces `[peak, low, mid, high]` at 50 bins/s using EQ cuts. SQLite v3 waveform BLOB/backfill, raw `track_waveform` IPC, no peaks in library listing. Queue prefetch at 15 s, repeat-one seek. MIDI EQ unity corrected to CC64 (previous center −2.4 dB and could not reach +6 dB). Removed duplicate queue disable.

UI: continuous chrome/elevated sheet, flat sections; keyboard-shaped console with central knobs/faders/dB meters/crossfader, A/B platters/vertical pitch, stacked detail waveforms, samples/clickable keymap. Key feedback/HUD, static overview/transformed overlays/detail tiles, mini view, Settings Escape.

Theme v2: five styles, type/texture/waveform controls, user color; generated Bayer textures/local Fontsource 5.3.0 fonts. Shared pixel ring/axle logo/UI/SVG/icon. Added SESSIONS S1–S10, ADR-009…012 and public README. Lessons: split static drawing/moving overlays; analysis fits decode pass; contrast tests both materials. No visual inspection during this redesign by preference.

### Authorized first visual review

Later authorized web-preview review at 1100/1440 px using `bun run dev`, no audio. Fixed drag text selection with `-webkit-user-select`/preventDefault/manual pointerdown focus. Chrome grain changed from 2 px/0.28 opacity to 1 px/0.10. Mixer made smooth; physical knob caps/LED glow/value-on-touch; fader grip; platter/pitch above full-width cue/transport (previously squeezed at 1440). Native app with tracks/other four styles still unreviewed.
