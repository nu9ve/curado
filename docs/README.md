# Documentation map

New here? Start with the [project README](../README.md) or [Spanish welcome](../README.es.md). To install, use [Setup](SETUP.md), including a prompt you can give your agent.

For ongoing development, read **Status → Architecture → Roadmap → Sessions**. Each document answers a different question; avoid duplicating current state everywhere.

| Document                          | Purpose                                                              |
| --------------------------------- | -------------------------------------------------------------------- |
| [SETUP](SETUP.md)                 | Install, update and troubleshoot with or without an agent            |
| [STATUS](STATUS.md)               | What exists, what was verified and what remains                      |
| [ARCHITECTURE](ARCHITECTURE.md)   | Audio, UI, library, MIDI and visual contracts                        |
| [DECISIONS](DECISIONS.md)         | Why approaches were chosen and when to reconsider                    |
| [CONTROLS](CONTROLS.md)           | Listen, mix, map controls and recover                                |
| [MIDI](MIDI.md)                   | Controllers: detection, presets and how to add one                   |
| [THEMES](THEMES.md)               | Visual language, styles, fonts and native header                     |
| [SUITE](SUITE.md)                 | Pinned core, adoption status and next cross-platform work            |
| [MIXER-VIEWS](MIXER-VIEWS.md)     | Hardware-inspired console proposals and capability gaps              |
| [PLATFORMS](PLATFORMS.md)         | Dependencies, distribution and OS differences                        |
| [WINDOWS](WINDOWS.md)             | Windows install, build, feature table and debugging                  |
| [INSTALLER](INSTALLER.md)         | The installers of Windows and the Mac: pages, rules, voice and files |
| [SUITE-WINDOWS](SUITE-WINDOWS.md) | Where curado stands against the nu9ve suite's Windows rules          |
| [QUALITY](QUALITY.md)             | Release gates and missing evidence                                   |
| [ROADMAP](ROADMAP.md)             | Priorities and dependencies                                          |
| [SESSIONS](SESSIONS.md)           | Dedicated work topics and completion criteria                        |
| [LICENSING](LICENSING.md)         | MIT OR Apache-2.0, paid/free distribution and obligations not done   |
| [CHANGELOG](CHANGELOG.md)         | Changes and lessons by session                                       |

Before changing code, read [AGENTS.md](../AGENTS.md). Start a session by choosing a verifiable priority and reading its dependencies. Close it by recording evidence, limits and a specific next step. Documentation is maintained explicitly; it does not update itself.

## Pictures

The pictures in `docs/assets` show the real interface in a browser, with invented tracks and a stand-in for the native side, so no one's music appears and nothing depends on a machine's library. With `bun run dev` running, `bun run docs:pictures` makes them again and `bun run check:input` plays keys and pointer together with real input events. They use Chrome, or the path in `CHROME`. The Metal picture needs the native window, so it is older. Pictures are made when asked for, as [AGENTS.md](../AGENTS.md) says of visual tests.

Technical documentation is in English. `README.es.md` is the Spanish entry point. The app defaults to Spanish; English localization is in progress. Made by [nu9ve](https://nu9ve.xyz).
