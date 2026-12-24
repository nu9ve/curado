# Licensing and distribution decisions

**Status: licensed under MIT OR Apache-2.0** since 2026-12-04 (ADR-042). curado's own code may be used under either [MIT](../LICENSE-MIT) or [Apache-2.0](../LICENSE-APACHE), at the user's option. The copyright holder is «The nu9ve authors», as in nu9ve/core. This is the suite's choice for all of its open code (nu9ve/core, the `nu9ve` agent and the open apps, curado among them), so a piece can move between curado and the core without relicensing.

## Why MIT or Apache-2.0

The maintainer wants broad freedom, including commercial forks, and is considering free downloads, donations and paid editions. Both licenses allow that. MIT is short and needs only the notice kept. Apache-2.0 adds an express patent grant and says that it grants no trademark rights (§6). Offering both, as the Rust ecosystem does, lets a user or another project take whichever fits. See the [MIT text and summary](https://choosealicense.com/licenses/mit/) and the [Apache-2.0 text](https://www.apache.org/licenses/LICENSE-2.0) and [summary](https://choosealicense.com/licenses/apache-2.0/).

The same permissions apply to other people: they could sell their own curado-based build. An open license cannot promise the author an exclusive market for the code it grants others permission to use. The names curado and nu9ve, their logos and icons are trademarks the license does not cover; a fork takes its own name and icon.

## Free downloads, donations and paid versions

These distribution models can coexist under a permissive license:

| Model                                               | What you can offer                                    | Practical implication                                                                                       |
| --------------------------------------------------- | ----------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| Free official build                                 | A download without payment                            | Still needs signing, notices, quality evidence and release infrastructure                                   |
| Donations / pay what you want                       | Optional support for development                      | Payment does not change code permissions or create exclusivity                                              |
| Paid official build                                 | Convenience, packaging, updates or a polished release | Others may also build and distribute the licensed code                                                      |
| Paid support                                        | Installation help, support or services                | Define service terms separately from the code license                                                       |
| A paid edition with additional proprietary features | Separately owned code distributed on different terms  | Audit dependency and contributor rights; code already released under MIT remains available under that grant |

Charging is not incompatible with open source. GPL also allows charging; its distinction is source-sharing obligations on covered distribution, not a ban on sales. [GNU on selling free software](https://www.gnu.org/philosophy/selling.html).

For curado, a straightforward starting model would be **MIT source + free local builds + optional donations**, leaving a paid official edition/support as a later product choice. No price, payment provider, paid feature boundary or release promise has been chosen. MIT grants already made cannot simply be revoked from existing recipients by switching a future release to different terms.

## Alternatives if your priorities change

| Option                                        | Main tradeoff                                                                                              | Fit for the stated preference                                                 |
| --------------------------------------------- | ---------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------- |
| MIT                                           | Very simple; commercial and closed forks allowed                                                           | Recommended for broad reuse                                                   |
| Apache-2.0                                    | Permissive plus express patent provisions and more notice requirements                                     | Strong alternative if patents matter                                          |
| MPL-2.0                                       | Distributed modifications to covered files remain available as source; separate files can use other terms  | Consider if sharing changes to curado files matters more than maximum freedom |
| GPL-3.0                                       | Broader copyleft/source obligations when conveying a covered combined work; commercial sales still allowed | Consider for reciprocal openness, not for preventing commercial use           |
| Proprietary or a custom noncommercial license | Greater restrictions; not the same open-source permission model                                            | Does not match commercial-fork freedom                                        |

[MPL FAQ](https://www.mozilla.org/en-US/MPL/2.0/FAQ/) explains its file-level scope; [GPL-3.0](https://www.gnu.org/licenses/gpl-3.0.html) defines its conditions. Do not add “no commercial use” to MIT and continue calling the result MIT. Dual licensing requires sufficient rights from all relevant owners; choosing it later is not a substitute for managing contributions now.

## What is still open

1. **Contribution terms:** nu9ve/core accepts contributions under DCO (`Signed-off-by`) with no CLA. Whether curado follows the same rule, and adds a `CONTRIBUTING.md`, is not decided.
2. **Brand and assets:** the trademark note above covers names, logos and icons. Screenshots and original demo material have no separate grant; the code license does not grant rights to third-party music or provider branding.
3. **Dependency obligations:** complete the license inventory for the locked Rust/JS trees and shipped assets, keep required texts/notices and provide covered source where required.
4. **Paid distribution:** choose product boundaries, pricing, support/refund terms, signing/notarization and the actual download/update channel before announcing a paid edition.

The three Rust packages and `package.json` declare `MIT OR Apache-2.0`; `package.json` stays `private` because nothing is published to a registry.

## Existing third-party material

This is a starting inventory, **not a completed compatibility audit**:

| Material                                                           | Evidence in this checkout                                                                                           | Remaining release work                                                                                                                            |
| ------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| rekordbox file formats (own reader, no code copied)                | Based on Deep Symmetry's public Crate Digger analysis; review interoperability and trademarks before commercial use |
| Signalsmith Rust wrapper, Stretch and Linear                       | MIT notices in `licenses/signalsmith-stretch/`; bundled through Tauri resources                                     | Retain notices and verify against actual shipped versions                                                                                         |
| Symphonia 0.5.5                                                    | Resolved crate metadata declares MPL-2.0                                                                            | `THIRD-PARTY.txt` has the text and the address of the exact source of each subcrate; none is modified                                             |
| Jersey 15, Pixelify Sans, Geist Mono, UnifrakturMaguntia, Michroma | Fontsource 5.3.0 packages each include their font license                                                           | Preserve the exact family notices when distributing bundled fonts; docs currently identify them as OFL 1.1                                        |
| Other Rust/JS dependencies, icons and generated/third-party assets | `Cargo.lock`, `bun.lock`, package metadata and source notices                                                       | On macOS `scripts/notices.ts` gathers them for each build (ADR-058). Windows does not bundle them yet; compatibility was not reviewed by a lawyer |
| Suite agent (`Contents/Helpers/nu9ve`)                             | Built from the pinned core; its own tree is `agent/Cargo.lock` (rustls, ring and others)                            | Included in the same notices                                                                                                                      |
| YouTube/SoundCloud/fractos content                                 | Embedded remote services, no grant of media rights through curado                                                   | Provider terms/media rights remain separate from the app's code license                                                                           |

Using an MPL dependency does not automatically require licensing every separate curado source file as MPL. It does create obligations for covered files when distributing them, including in executable form. Mozilla's [FAQ](https://www.mozilla.org/en-US/MPL/2.0/FAQ/) explains source availability and notices. Do not label an entire bundle “MIT only” or assume dependency source obligations disappear because the app is sold or given away.

The five font families' license texts are bundled from `licenses/fonts` since 2026-11-11, copied from their Fontsource packages. The macOS bundle also carries `licenses/THIRD-PARTY.txt`, `LICENSE-MIT` and `LICENSE-APACHE`. The Windows installer does not yet, so it is not a licensing-complete public release.

## Before a public release

Assemble third-party notices and source instructions (Symphonia's MPL-2.0 above all), check the actual distributable carries `LICENSE-MIT`, `LICENSE-APACHE` and the notices, and meet [Quality](QUALITY.md). The suite opens a repository with a new history of a single commit; the full history stays private.
