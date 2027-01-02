# MIDI controllers

How curado finds out what a controller is, maps it, and how a new controller becomes a preset anyone can use. The person's side of it is in [Controls](CONTROLS.md#midi); this page is the method and the contracts. Code: `nu9ve-midi` (messages, detection, physical profiles), `crates/midi` (curado mappings and probe), and `src-tauri/src/midi.rs` (ports, bindings, engine actions).

## What curado reads

| Message                                     | Read as                                                                                       |
| ------------------------------------------- | --------------------------------------------------------------------------------------------- |
| Note On / Note Off (Note On 0 is a release) | A button: pressed and released                                                                |
| CC 0–127                                    | A button (two states, always a 0 on release), an absolute fader/knob, or a relative encoder   |
| CC _n_ + CC _n_ + 0x20                      | One 14-bit fader or knob: _n_ carries the high 7 bits, _n_ + 0x20 the low 7, sent right after |
| Pitch bend                                  | One 14-bit absolute control (keyboard wheels, some faders)                                    |
| Relative encodings                          | `offset64` (64 still, 65 +1, 63 −1), `twosComplement` (1 +1, 127 −1), `signBit` (1 +1, 65 −1) |

Not read yet: SysEx, MIDI Clock, aftertouch, NRPN and program changes. curado sends nothing back to the chosen input, so its LEDs stay as the controller leaves them. A [grid controller](#grid-controllers) gets its lights from curado.

## The flow in the app

**Settings → MIDI.**

1. **Choose the port.** A controller curado knows (by the name of its port) is recognised, mapped by its preset if it has no mappings yet, and remembered. From then on curado connects it at launch and whenever it is plugged in again; pulling it out says so and waits.
2. **Explore an unknown one.** _Medir ruido_ listens for 3 s while nothing is touched: controls that send by themselves (a worn fader) are noted and never mistaken for the one you move. Then move one control at a time, letting go before the next. Each gesture shows what it was (`CH 1 · CC 0x13 · fader/knob 14 bits · 0–16383`), and _Ver controles vistos_ lists every control seen, its range, whether it moves by itself and what it does now.
3. **Learn.** Choose an action, press _Aprender_, move the control and let go. curado binds it with the kind it detected, so a 14-bit fader is read at 14 bits and a jog as an encoder, without asking. Learning a control again replaces what it did.
4. **Or follow a guided list.** _Asistente: controlador DJ_ asks for the controls most DJ controllers share (play, cue, sync, faders, tempo, EQ, filter, headphone cue, jog touch and turn, pads 1–4, crossfader, browse, load, headphone mix, master), one at a time; _Saltar_ skips what the unit lacks. _Asistente: teclado o pads_ maps keys or pads to the eight samples and the hot cues.

Bindings are stored per device in SQLite (`settings.midi`), the remembered port in `settings.midi-device`. Each binding names a command id with its argument, as a preset does (ADR-055); one stored in the old `{slot, kind, value}` shape is converted as it is read, after the setting as it was is copied to `settings.midi-before-commands`. One no command fits stays in the list as unavailable, with its reason and its old action, and never acts.

## Making a preset for a new controller

Anyone with the controller can do this from a terminal; nothing needs the app.

1. `bun run midi:probe` lists the inputs and says which have a preset. On Windows, close other DJ software first: WinMM lets one program open a port.
2. `bun run midi:probe "<part of the port name>" --log take.log` listens for 5 minutes (`--seconds N`). Touch nothing for the first 3 s. Then move every control once, in a fixed order, pausing about 2 s between controls: transport and buttons per deck, each fader end to end, each knob, the jog touched and turned and then its side, every pad in every pad mode, the same with SHIFT held, then the centre. Note the order: it is how a number gets its name.
3. `bun run midi:probe --replay take.log` explores the capture again and prints one line per gesture, then which of them a bundled preset already knows. Changing the detection and replaying is how its rules were tuned.
4. Define a versioned hardware profile with stable IDs, port aliases and evidence in nu9ve/core, then pin it. Follow the [profile format](../vendor/nu9ve-core/rust/nu9ve-midi/README.md#perfil-físico-v1). Mark an address verified when it was observed and record whether the gesture was identified.
5. Add the app mappings in `crates/midi/presets/<vendor>-<model>.json` and register the profile and mappings together in `crates/midi/src/preset.rs`. The hardware profile matches substrings of native port names. Two units of one model share the preset.
6. Keep a short timestamped capture with regression tests in core. The curado integration test uses that fixture to check that detected gestures have the same kind and LSB as the preset.

### curado mapping format

```json
{
  "profile": "pioneer-ddj-sb",
  "notes": ["The jog scale assumes 720 steps per turn."],
  "init": [{ "action": "fx.color_kind", "argument": { "deck": "a", "value": 6 } }],
  "mappings": [
    { "control": "deck-1-play-pause", "action": "deck.play_pause", "argument": { "deck": "a" } },
    {
      "control": "deck-1-tempo",
      "action": "deck.speed",
      "argument": { "deck": "a" },
      "range": [0.9, 1.1]
    }
  ]
}
```

- `control` is a stable ID from the hardware profile. `action` is a command id from curado's catalog (`crates/midi/commands.json`, ADR-045) and `argument` says which deck (`a`, `b`), sample pad (1–8) or beat FX unit (`a`, `b`, `master`) and, where it matters, the value, as `nu9ve-controller-map-v1` §3 writes a mapping (ADR-046). A continuous command (a fader, a knob, the jog) leaves `value` out: the control supplies it. `crates/midi/src/preset.rs` reads each into the engine's `{slot, kind, value}` and refuses an unknown id or an argument that does not fit. `jog` scratches while the top is touched and bends the tempo otherwise. `listMove` and `listLoad` go to the interface. Unmapped IDs remain part of the hardware profile.
- `scale` sets seconds of music per jog step (default 0.0025), rows per Browse step (1), or the part of 0–1 per step for an endless knob (1/128). `range` is the tempo's `[min, max]`, centred on 1. `invert` reverses an absolute control.
- `deadband` in a default mapping overrides the profile's calibration. The app uses its resolution-based default when both omit it. Saved bindings keep their own values and wire addresses, including rows saved before the profile migration; since ADR-055 they are stored as command ids too.
- `init` selects mixer defaults, such as Filter for the knobs printed FILTER. It applies when there is audio output and the mode permits the action, once per engine generation for that connection.

## How detection decides

A **gesture** is everything the controller sent while a control was moved. It ends when the controller is quiet for 400 ms, or at once when the last held note is let go and nothing else moved. A held note waits up to 5 s for what it modifies, so SHIFT and a pad is the pad.

`classify` in the [pinned reader](../vendor/nu9ve-core/rust/nu9ve-midi/src/detect.rs) then:

1. Pairs **14-bit** halves: CC _n_ below 0x20 with CC _n_ + 0x20 arriving within 2 ms after it.
2. Folds **mirrors**: CCs on the same channel that sent exactly the same values at the same time (the DDJ-SB FX knob sends three) go under the lowest number.
3. Decides each control's **kind**. Notes are buttons. A CC with only 0 and 127, or at most two values including 0 in a few messages, is a button. Values repeated back to back, or jumping between the two ends, are an encoder, because absolute controls only send on change; the encoding comes from where the values sit. Anything else is absolute.
4. Drops **too little**: a release with no press, fewer than 3 messages that are not a button, or an absolute control that moved less than 2% in under 10 messages (a worn fader drifting while something else was pressed).
5. Prefers controls not found **noisy**, then, when learning, the kind the action wants (a button for play, a continuous control for a fader), then the control that sent most, then the one touched last.

## Reading while playing

- **Buttons** act on press. `roll`, `releaseFx`, `fxTouch` and `jogTouch` also act on release. On/off actions (`sync`, `keyLock`, `channelCue`, `slip`, `rollSlip`, `reverse`, `beatFxOn`, `fxSlot1On`–`fxSlot3On`, `quantize`, `masterCue`, `autoGain`) flip what the engine reports, so the controller and the screen never disagree.
- **Absolute** values become 0–1 with the centre detent (64 of 127, 8192 of 16383) at exactly 0.5, so EQs, filters and tempo rest on unity. Then each action's range applies (`continuous()` in `midi.rs`).
- **The noise gate.** A message that arrives alone (more than 40 ms after the previous one) only counts when it has moved at least `deadband` from the last value that counted; messages in a movement always count, at full resolution. On the DDJ-SB an untouched tempo fader stepped 48–64 of 16383 about once a second and drifted 5% in three minutes; a hand sends every 2–10 ms. Measured on the full capture: with the preset's 0.8%, 35 of the untouched fader's 152 messages in 160 s got through (the drift, in steps of 0.8%, about 0.16% of tempo at ±10%), and 228 of 230 while it was moved by hand. With 0.2%, 150 of 152 got through. Default: 0.2% for 14-bit, which only quiets a resting fader's last bit; none for 7-bit.
- **Relative**: `jog` sends `jogMove` while the top is touched and `jogBend` otherwise, letting go 60 ms after the last step; `listMove` moves the list; an endless knob on a parameter keeps its own position, starting at the middle.
- `listMove` and `listLoad` reach the interface as a `midi:local` event and go through the same path as the keyboard's arrows. Everything else goes to the engine through the same `Action` contract as the keyboard and the screen.

The MIDI input callback copies three bytes into a lock-free queue of 256 and returns. A worker reads at most 64 messages every 2 ms, which is where all of the above happens. A remembered port is looked for every 2 s.

## Held controls and feedback

A roll, jog touch, Build Up, Ducking or touch effect has a matching end. Native MIDI remembers the end only after submitting the press. The latest roll wins within a controller and touch effects end by kind. Starting a scratch resets any active rim bend. Losing the chosen input, changing mappings or starting learn/noise measurement releases held controls. A Launchpad page change, disable, ownership change or lost port releases its pads. On input overflow curado discards queued presses and releases the holds. Press again once the input is stable.

The HUD gets a bounded batch of mapped engine actions. A flash confirms submission, not the audible result. This is separate from sending LED messages to hardware. The current DDJ-SB preset is input-only. The grid keeps its own lights.

## Controllers without a preset

A controller curado has no preset for is mapped by its **class** (`nu9ve-controller-map-v1` §7, [ADR-054](DECISIONS.md)). The class comes from its profile (`grid`, `dj`, `keys`, `mixer`), or `generic` for a device no profile names. Three layers, the first that maps a control wins:

1. **The device:** what the person learned on that port (and, for the DDJ-SB, its preset).
2. **The class:** curado's entry in [`crates/midi/classes.json`](../crates/midi/classes.json), by role (`fader-1`, `knob-3`, `pad-2`, `solo-1`…).
3. **By default:** what the class leaves, from curado's default catalog in its order: absolute controls get the continuous actions without a deck (crossfader, headphone mix, sampler level, headphone level, master), buttons and pads the triggers (play A/B, sync, load, headphone cue, hot cues, samples, auto loop…). A fader past those five stays free: §7.4 gives continuous actions no argument, so it cannot pick a deck.

| Class     | curado's entry                                                                                                                                                                                                                                                                            |
| --------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `dj`      | Off. A DJ controller is read by curado's own MIDI with its preset or what is learned, never by class.                                                                                                                                                                                     |
| `mixer`   | Knobs 1–4 / 5–8: EQ high, mid, low and filter of A / B. Faders: volume A, volume B, crossfader, headphone mix, tempo A, tempo B, sampler level, master. Mute, solo, arm 1–2: play, headphone cue, sync. Transport: play/pause both, stop, list ◀▶ (rewind, forward), load A/B (track ◀▶). |
| `keys`    | Pads 1–8: samples 1–8. Knobs: volume A, B, crossfader, headphone mix, filter A, B, low EQ A, B. Mod wheel: sampler level. Sustain: play/pause both. Pitch bend: nothing. Keys: by default.                                                                                                |
| `grid`    | Faders 1–4: volume and EQ high/mid/low of A; 5–8 of B; 9: crossfader. Pads: by default, from the first. The Launchpad Pro keeps its own pages: its free controls are kept from the class.                                                                                                 |
| `generic` | By default only, as the controls are first touched.                                                                                                                                                                                                                                       |

**Who reads it.** With the nu9ve agent serving curado on macOS or Windows (pending Windows verification), `curado.json` carries the class entries, the agent opens the device (a device no profile names too, from agent 0.7.1) and routes values, steps and presses to curado, which reads them as its own controls. On the port chosen in Settings → MIDI, the controls the person learned are kept from the agent, so nothing is driven twice. Without the agent (none installed or the grid turned off), curado resolves the chosen port itself with the same `resolve` and keeps the result under the person's bindings, never saved; a port no profile names is learned as it is touched (`Discovery`). Settings → MIDI then says the class and how many controls it drives. The agent reads 7-bit values; curado's own MIDI pairs 14-bit halves when a profile names them.

## Known controllers

| Controller                           | Preset                          | Evidence                                                                                                                                                          |
| ------------------------------------ | ------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Pioneer DDJ-SB                       | `pioneer-ddj-sb`                | WinMM capture on 2026-11-17, CoreMIDI capture on 2026-11-22. 125 controls listed, 95 mapped. See [Status](STATUS.md).                                             |
| Novation Launchpad Pro (first model) | `novation-launchpad-pro` (grid) | The suite's profile v2 with lights, seen working with nüün and the nu9ve agent. In curado: tests only, not yet played. See [Grid controllers](#grid-controllers). |
| Korg nanoKONTROL2                    | By class (`mixer`)              | Core profile v1 from the manual (factory CC mode), not seen on the device. Tests only.                                                                            |
| Akai APC mini                        | By class (`grid`)               | Core profile v2 from the manual, without lights. Tests only.                                                                                                      |
| Akai MPK mini mk3                    | By class (`keys`)               | Core profile v1 from the manual (factory program). Tests only.                                                                                                    |

**DDJ-SB in short.** Decks on channels 1 and 2, FX units on 5 and 6, the centre on 7, deck 1 pads on 8 and deck 2 pads on 9. Faders, EQs, filters, crossfader, headphone mix and FX levels are 14-bit. Buttons send Note On 0x7F and then 0x00. Jogs are `offset64`: touching the top is note 0x35, turning it CC 0x23, the side CC 0x21. Browse turns on CC 0x40 on channel 7 with `twosComplement`. Its press sent note 0x41 in the Mac capture. The Windows capture also included CH 7 note 0x65, whose physical gesture needs reconfirming. Both notes are listed without a default action. Pads are hot cue 0x00–0x03, auto loop 0x10–0x13, manual loop 0x20–0x23 and sampler 0x30–0x33. SHIFT adds 0x08. Master and headphone level are analog. Both tempo faders on the unit tested moved by themselves on Windows. The short idle window on Mac saw no events. CC 0x05/0x25 on each deck channel sent a few values with nothing touched on Windows and has no known control.

### DDJ-SB tempo and auto-loop controls

SHIFT + KEY LOCK sends note `0x60` on the deck channel according to the
[Pioneer MIDI table](https://www.pioneerdj.com/-/media/pioneerdj/software-info/controller/ddj-sb/ddj-sb_list_of_midi_messages_e.pdf).
It cycles the same ±6/10/16/50% range as the console's TEMPO button. The next
movement of a stock tempo fader uses that range. Each deck starts at ±10%.
A learned mapping on the shifted note takes precedence.

**Tempo pickup.** After a range, track or software tempo change, move the
physical fader through the current deck tempo to take control. The crossing
keeps the tempo steady. Subsequent fader motion applies normally. If the tempo
is outside the chosen range, expand the range or gradually drag the on-screen
fader back within it. curado displays the actual percentage even when its cap
sits at the rail edge.

In AUTO LOOP pad mode, press once to start and again to exit. Press a
different length to resize the playing loop. Only the first Note On before
release counts as a press. Existing stock bindings gain this behavior when
read and learned bindings retain their configured actions.

### DDJ-SB v1 coverage

The pinned [physical profile](../vendor/nu9ve-core/data/midi/pioneer-ddj-sb-v1.json)
lists 125 address entries. The [curado preset](../crates/midi/presets/pioneer-ddj-sb.json)
maps 95 of them. The table describes stock assignments and labels features that
need an additional mapping or software behavior. Saved bindings take precedence.

| Control group                             | Works through the current action contract                                                                                                                                                                             | Remaining                                                                                                                                                                                                 |
| ----------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Play, deck CUE and SYNC                   | Play/pause, sync toggle and jump-and-play at hot cue A (first sound if unset).                                                                                                                                        | A separate temporary transport cue with set, return and hold-to-preview behavior needs a new deck action and release semantics.                                                                           |
| Key Lock and tempo                        | Key Lock toggles pitch preservation. The 14-bit fader uses per-deck range, dead band and pickup. SHIFT + KEY LOCK cycles ±6/10/16/50% via the stock Key Lock fallback for note 0x60, outside the 125 profile entries. | Confirm both hardware buttons, the range change, direction, center and pickup. A custom binding on 0x60 wins over the fallback.                                                                           |
| Jog top, touch and rim                    | Touch and rotation are mapped to scratch, and the rim to bend without touch. The screen platter reuses the existing pointer gesture.                                                                                  | Verify scratch/bend and measure a full turn. The unbound VINYL buttons need a shared per-deck jog-mode action for MIDI. Shifted jog seek needs confirmed addresses and a mapping/gesture rule.            |
| SHIFT and pad-mode buttons                | The DDJ-SB sends different pad notes according to mode and SHIFT. Standalone SHIFT and mode notes need no mapping for these pads to work. Screen modes and SHIFT are local to the view.                               | Physical mode/SHIFT indicators in the view need MIDI-to-UI state. Controllers that send the same pad notes under SHIFT need a software layer for that behavior.                                           |
| Hot Cue pads                              | Four per deck. Stock MIDI jumps and plays; SHIFT clears. Screen pads save an empty position or loop and recall a saved cue.                                                                                           | A stock physical pad that saves when empty needs state-dependent dispatch; existing save and recall actions can be reused.                                                                                |
| Auto Loop pads                            | 1/2/4/8 beats. Same length toggles off, a different length resizes. All four shifted pads toggle the current auto loop in curado.                                                                                     | Individual shifted half/double assignments could use the existing `loopScale` action after hardware verification.                                                                                         |
| Manual Loop pads                          | IN, OUT, reloop/exit and halve. SHIFT pads 1, 2 and 4 jump −4/+4 beats and double.                                                                                                                                    | Shifted pad 3 has no default. Loop activation independent of the toggle would need explicit semantics.                                                                                                    |
| Sampler pads                              | Deck A triggers global slots S1–S4; deck B triggers S5–S8. The screen can load or replace a sample from the library.                                                                                                  | The eight shifted notes are unmapped. Sample stop can reuse the existing `pause` action.                                                                                                                  |
| Browse and LOAD                           | Browse rotation moves through the current list and each LOAD selects its corresponding deck. The screen routes through the same list/load functions, including device libraries.                                      | Browse press has a captured address and needs a local MIDI action/binding to open or focus the library. Recheck both physical LOAD buttons.                                                               |
| Mixer EQ, faders and crossfader           | Three-band EQ and channel faders per deck, with shared crossfader.                                                                                                                                                    | Confirm hands-on response on both decks.                                                                                                                                                                  |
| Filter and headphone cue                  | Both 14-bit FILTER knobs drive the channel's bipolar Color FX amount. Factory initialization selects Filter. Channel CUE and headphone mix are mapped, with independent monitoring on a four-channel output.          | Listen to both filter directions and check cue with the fader down. A software equivalent of FILTER FADE would need crossfader-linked DSP; the official MIDI table lists no input message for the button. |
| FX, analog levels and remaining addresses | FX buttons 1–3 toggle that channel's FX slots 1–3 (`fx.slot1_on` …); the primary FX level pair is their shared depth (`fx.slots_depth`, ADR-052). Master and headphone level are hardware analog controls.            | Four FX level mirrors intentionally have no extra binding. Three addresses remain unidentified. LED feedback needs MIDI output.                                                                           |

The manufacturer's expanded pad modes and shifted transport, mixer and FX
gestures include addresses outside v1. Confirm any candidate addresses on
hardware before adding bindings. The shared profile describes the wire
messages; the preset and this view use curado's actions.
[Pioneer hardware diagram](https://www.pioneerdj.com/-/media/pioneerdj/software-info/controller/ddj-sb/ddj-sb_hardwarediagram_serato_dj_pro_lite_e2.pdf/)
and [MIDI message table](https://www.pioneerdj.com/-/media/pioneerdj/software-info/controller/ddj-sb/ddj-sb_list_of_midi_messages_e.pdf/).

### DDJ-SB layout and playback check

1. With RX3 selected, connect the DDJ-SB and verify that DDJ-SB is suggested
   while RX3 stays active. Use Browse, LOAD A/B and Play on the controller
   while RX3 is still visible.
2. With both decks sounding, put one deck in a 4-beat loop and sync it to the
   other. Select DDJ-SB, then switch back to RX3. Confirm uninterrupted audio,
   the same tracks, advancing clocks, preserved loop and sync, and working
   MIDI/custom bindings. Try crossfader or gain while each view is active.
3. On DDJ-SB, check hot cue recall/clear, auto-loop repeat and resize, manual
   loops, both jog surfaces, Filter, channel cue with the channel fader down,
   and SHIFT + KEY LOCK followed by a gentle fader pickup. Check elapsed
   time, BPM and both key notations from a small window.
4. Select DDJ-SB with another mapped controller. Verify that its original
   mappings still drive both decks, then reopen curado to verify the saved
   layout.

These checks require a running app. Physical gestures, sound, headphone
routing and controller exchange require the corresponding hardware. The
automated suite covers layout selection/storage contracts, MIDI capture
replay and dispatch, tempo pickup and loop behavior.

## Measure a DDJ-SB jog

Mark a starting point. Record one slow full turn in one direction on one surface of one deck. Keep still during the first three seconds and stop precisely at the mark. Use a fresh filename each time.

```sh
bun run midi:probe DDJ-SB --seconds 20 --log turn-a-top.log
bun run midi:probe --replay turn-a-top.log --ddj-turn
```

Repeat clockwise and counterclockwise on each top and rim. The probe sums signed encoder steps using the pinned profile. For a complete turn it reports `1.8 / abs(steps)` seconds per step at 33⅓ rpm. It refuses mixed surfaces, direction changes and empty turns. It cannot tell a partial turn from a full one. Compare several takes before changing the preset. The existing 720-step estimate is unchanged. The bundled capture mixes gestures and cannot establish a scale.

## macOS hardware check

1. Connect the DDJ-SB and LPLBZ. In **Settings → MIDI**, choose **PIONEER DDJ-SB** and confirm the recognised preset and activity. Use the current mappings if already set. Measure noise with both tempo faders untouched, then leave the controls idle for at least a minute while the decks are playing to check for pitch drift.
2. In **Settings → Audio**, select **PIONEER DDJ-SB** and apply with the automatic buffer before loading decks. The stream opens in CoreAudio with four channels at 44.1 kHz on the tested Mac. curado routes master to 1–2 and cue to 3–4. Verify speakers and headphones separately with the hardware levels down first. Turn on channel CUE, close that channel's fader and check that it stays present in headphones only. Try headphone mixing, master cue and Touch Preview. The mixer and headphones must use the same four-channel output for this check.
3. Open **Mix** and start with the generated demo. Test both PLAY/PAUSE and CUE buttons, sync and key lock, faders/EQ/filter/crossfader, and tempo direction and centre detents. Verify SHIFT + KEY LOCK on both decks and move each fader at ±10%, ±16% and ±50%. On each jog compare side bend with touched scratch, then [measure each jog](#measure-a-ddj-sb-jog). Exercise each pad mode and SHIFT, checking that held rolls and release FX stop on release. Press the same AUTO LOOP pad twice and then a different length while playing.
4. In the library or Mix list, turn Browse both ways and press each LOAD. On LPLBZ, pick a known playlist and load two tracks with known grid or cues. Compare their metadata and listen after loading. Keep XML import into rekordbox as its own check with a backed-up rekordbox library.
5. Pause both decks and unplug/replug only the controller. Verify that MIDI returns with the same mappings. Then explicitly verify audio recovery or reapply the output if required. Relaunch to check the remembered MIDI port. Repeat MIDI learn with the Komplete's MIDI input if an external controller is attached.

The last Mac capture saw the right PLAY/PAUSE and Browse press. The left
PLAY/PAUSE note and right LOAD were absent from that capture. If a control
seems unresponsive in curado, isolate it on the command line with
`bun run midi:probe DDJ-SB --seconds 30`. The 2026-11-22 measurements cover
terminal capture and silent stream acknowledgement. The maintainer has used the DDJ-SB on Mac. Recheck saved mappings after migration, independent headphone routing and reconnect on the current build.

curado remembers the MIDI input. Audio starts on the system default at
launch, so choose the Pioneer again if another device is the default.

## Grid controllers

A grid controller is not chosen as the MIDI input: curado finds it by its port name, opens its input and output by itself and keeps it next to the chosen input. Today that is the original **Launchpad Pro** in Programmer layout, with the suite's profile (`novation-launchpad-pro-v2.json`, embedded by `nu9ve-midi`). Code: `crates/midi/src/grid.rs` (the page format and its checks), `crates/midi/presets/novation-launchpad-pro.json` (the pages) and `src-tauri/src/grid.rs` (ports, presses, lights). ADR-050.

**The set-up decides the pages.** A preset may say what its controller brings: the DDJ-SB's says `"provides": ["mixer"]`. A grid page or pad can carry `"when": "mixer"` or `"unless": "mixer"`. With only the Launchpad, it carries the mix; with the DDJ-SB connected too, what the mixer already does leaves the grid and other things take its place. A page that goes away while shown gives way to the first one shown, and held pads end what they hold (roll, release FX) first.

| Page       | Shown           | Each half (left deck A, right deck B, mirrored)                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| ---------- | --------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Deck       | Launchpad alone | Hot cues 1–8 · loops 1/2/4/8 (Shift: roll ¼–2) · IN, OUT, ½, ×2 · kill LOW, MID, HI, filter to centre · jump −4, roll ½, roll 1, jump +4 · SYNC, MASTER, KEY, SLIP · PLAY, CUE, PFL, REV                                                                                                                                                                                                                                                                                                                 |
| Pads       | With a mixer    | The same, with roll ¼–2 on row 5 instead of the kills · SLIP, REV, BRAKE (release FX), KEY · −1 st, +1 st, KEY SYNC, QUANT                                                                                                                                                                                                                                                                                                                                                                               |
| Mezcla     | Launchpad alone | Four columns of eight pads, filled from the bottom: VOL (white), FILTRO (cyan), TRIM (yellow), ECHO (pink)                                                                                                                                                                                                                                                                                                                                                                                               |
| EQ         | Launchpad alone | LOW red, MID green, HI blue columns, low on the left; the fourth column kills each band (a point at 0), the master's headphones and auto gain, master and phones levels                                                                                                                                                                                                                                                                                                                                  |
| FX         | Always          | Color FX 1–6 and off · beat FX kind (8) · division ¼–2 · depth · beat FX on and a filter point · release FX. Shift aims beat FX at the master unit                                                                                                                                                                                                                                                                                                                                                       |
| Sampler    | Always          | Samples 1–8 as 2×2 blocks, bank −/+, sampler level · transpose −3..+4 per deck · KEY, KEY SYNC, ±1 st                                                                                                                                                                                                                                                                                                                                                                                                    |
| Biblioteca | Always          | Not mirrored. Rows 1–2 the first 16 playlists (Shift: 17–32), lit when shown · rows 3–6 a map of 32 tracks of the list from the selected one's page, colored by how each fits the master deck: green key and tempo (±6 %, or double/half), yellow one of them, red neither, white not analysed; the selected one bright · row 7 −10, −1, top, only fitting, sort by BPM, sort by key, +1, +10 · row 8 load A, load A with sync, headphone cue A, playlist −/+, headphone cue B, load B with sync, load B |

The bottom row is the crossfader in 8 places when curado is the mixer; with a mixer it is beat FX A/B/master, PFL A/B and sample bank −/+.

**Layout.** Top 1–2 move the list, Top 3–4 load to A or B, Top 5–6 switch curado to Player or Mix, Top 7–8 go to the previous or next page. Shift (Left 1) saves a hot cue, Delete (Left 4) removes it. The right column picks a page, the first shown page on Scene 1; the shown page is bright, the others dim. Page and mode buttons are the grid's own actions (`surface.page.next`, `surface.page.previous`, `app.mode` with 0 or 1): the mode goes through the interface like the screen's own switch, so the transport and queue rules of a mode change still apply. In Player mode the engine refuses deck B, as it does from the keyboard.

**Lights.** Color says what a pad does, the same on every page; brightness says its state; the half says the deck. From the engine's snapshot 25 times a second and at once after a press. Hot cues pink (an empty one dim white), loops orange, IN green and OUT red (bright while looping), loop size and roll yellow, 4-beat jumps purple, SYNC blue, MASTER cyan, KEY green, SLIP white, PLAY green, CUE white, PFL purple. EQ is LOW red, MID green, HI blue, left to right, on the Deck and EQ pages alike; the filter is cyan everywhere; beat FX kinds blue, color FX purple, samples orange, banks white. On the top row the list is white, loading green and Player/Mix blue. A page's Scene button wears its page's color: Deck and Pads pink, Mezcla white, EQ green, FX purple, Sampler orange. A saved cue, the loop that plays, an engaged toggle, the master deck, the crossfader's place, a killed band, a filter off its centre, a sounding sample and a held pad are bright; the rest dim, and an empty sample pad dark. `LightBoard` from `nu9ve-midi` sends only what changed, packed in the profile's batches.

**Kills and the filter pad.** From the centre, a kill sends its band to 0 and the cyan pad sweeps the filter down (to 20 % of its travel); from anywhere else, either brings the control back to the centre. Shift raises and Delete lowers the band or the filter a step (1/16 of the travel) per press. The EQ page's kills do the same.

**Three layers: Shift (Left 1), Click (Left 2) and Delete (Left 4).** Each changes what some pads do and their color while it is held; Delete wins over Click, Click over Shift. A press on an empty hot cue saves it, so Shift is free. On the Deck page:

| Pads            | Shift                                               | Click                                                                                                                                                    | Delete              |
| --------------- | --------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------- |
| Hot cues, row 1 | Save the playing loop as that cue (orange)          | Touch FX ECHO, TRANS, STUTTER, RECYCLER on the channel's touch unit, while Click and the pad are both held (blue); several at once, each ends on its own | Clear the cue (red) |
| Hot cues, row 2 | Loop cue (orange)                                   | Samples 1–4 on A, 5–8 on B (orange; dark when empty)                                                                                                     | Clear the cue (red) |
| Loops 1/2/4/8   | Roll ¼–2 (yellow)                                   |                                                                                                                                                          |                     |
| Roll pads       | A quarter of the pad's roll, 1/16 at least (yellow) |                                                                                                                                                          |                     |
| IN · OUT        | Move the loop back · forth by its length (cyan)     |                                                                                                                                                          |                     |
| ½ · ×2          | Exit or re-enter the loop (white)                   |                                                                                                                                                          |                     |
| Kills, filter   | Raise a step                                        |                                                                                                                                                          | Lower a step        |
| Jump −4 · +4    | Jump −16 · +16 (pink)                               |                                                                                                                                                          |                     |
| SYNC · KEY      | Original tempo · key sync                           |                                                                                                                                                          |                     |
| PLAY · PFL      | Stutter from cue 1 · master in the headphones       |                                                                                                                                                          |                     |

On Mezcla and EQ, Shift on a column pad moves the control 1/32 of its travel toward that pad, for fine adjustment. On the top row, on every page, Shift on Up and Down shows the previous or next playlist (a notice names it) and Click on them moves ten tracks. Click lights blue while held.

**On screen.** The side panel's **midi** tab draws the shown page as the Launchpad does (a 10 × 10 frame, Scene buttons in their pages' colors, the current one bright), names each pad on pointing, previews the Shift and Delete layers, and lists what each color means on the page. Knobs, faders and keys of the console that the current page drives carry a small dot in the pad's color; the setting that hides key badges hides them too. The grid sends its shown page to the interface with its state (`GridStatus.pads`) 25 times a second.

**Columns of pads.** A pad that sets a continuous command carries a `position` (0–1). A column lights as a bar up to where the engine is (`"show": "bar"`, the default), only the pad at that place (`"point"`, a kill) or while a centred control is off its centre (`"away"`, the filter pad). On a control whose rest is the centre (EQ bands, trim, filter, crossfader), pressing its lit pad again returns it to the centre: a kill pressed twice restores the band.

**Starting state.** `init` actions are sent once to each new engine when their condition holds: alone, the Launchpad sets each deck's color FX to FILTER so the FILTRO column works at once.

**Quitting.** When curado quits, by Quit, the tray or SIGTERM/SIGINT (a handler only flags it; the MIDI thread calls the same exit), it turns every pad off on `RunEvent::ExitRequested` (and again, a no-op, on `Exit`), waits 80 ms for CoreMIDI to send it and then closes the Launchpad's ports (`Grid::shutdown`), as `nu9ve-surface-v1` §7.1 asks. Closing the window while the tray icon is on only hides curado, which keeps playing and keeps the grid. A crash or SIGKILL cannot let go; the next app to open the device redraws it.

**Sharing the device: through the nu9ve agent.** When the nu9ve agent runs (`nu9ve agent serve`, started by nüün or Stalker), it owns the Launchpad and curado is a client of `nu9ve-surface/1` through the core's Rust crate `nu9ve-surface` (ADR-051); without it, curado opens the device itself (direct mode), as before. The client tells curado who owns it (`GridStatus.owner`: `agent`, `waiting`, `direct`, `off`), and curado follows `nu9ve-surface-v1` §7.1: on taking over, it turns its pads off and closes its ports inside the client's notice, before `hello`; when the agent goes away, it waits 2 s and opens the device with `forget`; on quitting, every action `off`, 350 ms, `bye`. When curado's window comes to the front it sends `focus`, so the agent shows curado's page (§5); Session on the Launchpad still cycles the apps.

- **What the agent reads.** The agent knows a flat map per app and does not know pages or layers yet. curado writes `controllers/_/curado.json` (§6) for the page shown, and again when the page or the set-up changes: each pad's own action and argument (a pad with a position carries it in the argument, so every pad of a column has its own state), the modifiers as momentary actions `grid.shift`, `grid.click` and `grid.delete`, and the Scene buttons as `surface.page.<id>` of the pages shown. Every action is a momentary trigger, so a held pad ends on release. Two pads with the same action and argument but different colors (hot cue 1 and the CUE pad) carry their color in the map.
- **What curado keeps.** The agent sends the action with its `control`; curado reads that control in its own grid file with the modifiers held, so the layers, positions, steps, toggles with the centre and the empty hot cue that saves stay curado's. The lights stay computed from the engine snapshot 25 times a second; curado sends them as the state of each action and argument with its own light (color, dim), and the agent sends only changes to the device.
- **Agent version.** Object arguments need the agent 0.6.1 (`features: ["object_arguments"]`). With an older agent the pads do not route and stay dark; the grid settings say so.

**The person's grid, per profile.** curado reads `controllers/<profile>/curado.grid.json` next to the agent's maps (`~/Library/Application Support/nu9ve/controllers`, `%LOCALAPPDATA%/nu9ve/controllers` on Windows, or `NU9VE_CONTROLLERS_DIR`) when it exists, in the format below, and falls back to its own when it does not or does not read (the settings show why). **Settings → MIDI → Grid → Make my own grid** writes curado's grid there, never over an existing one. curado checks the file every 2 s and takes changes without a restart, in direct mode and through the agent alike: one file, one truth. Its name is not an app's, so the agent and nüün skip it. curado does not run with a profile of the person yet, so the folder is `_`; when it adopts `nu9ve-profile-v1`, the same code takes the profile's folder. Editing through the agent's MCP needs tools the core does not have yet (below).

**What the suite's map cannot say yet.** These are asks for the core, recorded in ADR-051; curado does not work around them with fake actions or arguments:

1. **Pages inside an app** (§11, §10.5): until the agent carries `pages` and `subpage`, curado rewrites its flat map when the page changes.
2. **Modifier layers**: Shift, Click, Delete as held modifiers that change a pad's action and color. The agent sends the pad's own action; curado reads the layer by the control.
3. **A light per control**: the agent keys a state by action and argument, so two pads with the same action show one state; only a mapping's `color` tells them apart, and it then hides the layer colors on those pads.
4. **Pads that set a position**, shown as `bar`, `point` or `away`, with relative `step`/`toward` layers: expressed today as a trigger whose argument carries `position`; a continuous action on a button only toggles 0 and 1 (§4).
5. **`idle` colors and per-state colors**: carried today in the state's light, which a mapping's `color` overrides.
6. **`init` actions per set-up** and **capabilities** from the controllers connected (§10.6): curado still reads them from its own presets.
7. **MCP tools** of `nu9ve-mcp` to read and write an app's map per profile (today none; nüün only reads them).

### Grid file format

```json
{
  "profile": "novation-launchpad-pro",
  "modifiers": { "shift": "left-1", "delete": "left-4" },
  "pageControls": ["right-1", "right-2"],
  "pages": [
    {
      "id": "deck",
      "title": "Deck",
      "color": "pink",
      "unless": "mixer",
      "mappings": [
        {
          "control": "pad-1-1",
          "action": "deck.hot_cue",
          "argument": { "deck": "a", "value": 0 },
          "color": "pink",
          "idle": "white",
          "shift": {
            "action": "deck.save_hot_cue",
            "argument": { "deck": "a", "value": 0 },
            "color": "white"
          },
          "delete": {
            "action": "deck.delete_hot_cue",
            "argument": { "deck": "a", "value": 0 },
            "color": "red"
          }
        }
      ]
    }
  ],
  "mappings": [
    {
      "control": "bottom-1",
      "action": "mixer.crossfader",
      "color": "white",
      "position": 0,
      "unless": "mixer"
    }
  ],
  "init": [
    { "action": "fx.color_kind", "argument": { "deck": "a", "value": 6 }, "unless": "mixer" }
  ]
}
```

Actions and arguments are the catalog's, read like a preset's. `color` is one of the nine of `nu9ve-controller-map-v1` §2, `idle` an optional other one for the dim state, and a `shift` or `delete` layer may carry its own `color` and, on a pad with a position, a `step` (a relative move of ±1 at most, `"toward": true` to go toward the pad's place); `modifiers.click` names an optional third layer key, `click`, on any mapping. A layer's `"hold": "both"` makes what it starts last only while the pad and that layer's modifier are both held, so letting go of either ends it; `"pad"`, the default, leaves it to the pad (the bundled touch pads use `both`). The library kinds (`library.playlist_move`, `library.playlist`, `library.pick`, `library.top`, `library.compatible`, `library.sort`, `library.load_sync`) are carried out by the interface, which owns the list, its selection and the playlists; it sends the grid what the library page shows with `midi_grid_library` (each playlist there or shown, each map track's fit and selection, the filter and the sort), and the grid lights from it. The map and Shift on Up/Down cover the list shown, local or on a device (USB): a device's playlists are its own, so stepping never leaves it for the local ones. A touch pad's release ends only its kind (`fxTouchEnd` with kind + 1; 0 ends them all), so several touches held at once each stop on their own. Besides the catalog, a grid has its own actions: `surface.page.next`, `surface.page.previous`, `app.mode` (0 or 1), `loop.move` (deck, ±1: a beat jump of the loop's own beats), `deck.tempo_reset` (deck: speed back to 1) and `fx.beat_touch` (unit and beat FX kind: on while held; kept for older files, it now plays on the touch unit like the catalog's `fx.touch`, which the bundled grid uses, ADR-052); `show` is `bar`, `point` or `away` for positioned pads. The file is refused when, for any set-up, a control means two things on one page, lands on a modifier or page button, no page is shown, or a position is given to a button. The file is generated by hand from a short script; keep both halves mirrored (a test checks it).

## What is missing

- **The grid through the agent, on the device.** The client is in place (ADR-051). Verify the Launchpad with the current agent and again in direct mode. The screen's pad mode following the grid's page, and the core asks above.
- **LEDs on the DDJ-SB.** The grid has lights; the DDJ-SB still needs per-preset feedback: it lights a button when its own note is sent with 0x7F.
- **Jog calibration.** The 720 steps a turn is assumed. Record one full turn of each jog with the probe and set `scale`.
- **Soft takeover for more parameters.** Native pickup now covers absolute MIDI tempo. Other absolute mappings still apply immediately.
- **Software SHIFT layers** for controllers that do not change their notes under SHIFT.
- **Identifying a model** by the MIDI identity request (SysEx `F0 7E 7F 06 01 F7`) when port names are generic, and **user presets** saved, exported and shared as the same JSON.
- **Checked on hardware:** WinMM and CoreMIDI captures exist. Listening and playing from the DDJ-SB in curado, in-app hotplug and ALSA hardware remain open.
