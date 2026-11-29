<div align="center">

<img src="docs/media/mockup-hero.png" alt="BeatByte: the song browser, a song in play on the 3D stage and the results screen, side by side under the BEATBYTE wordmark" width="100%"/>

**An original five-lane rhythm game in Rust. Your music, the community's charts, a 3D stage that plays along.**

<h2>🌐 <a href="https://beatbyte.celox.io">beatbyte.celox.io</a></h2>

<a href="https://beatbyte.celox.io"><img src="https://img.shields.io/badge/website-beatbyte.celox.io-8fe3ff?style=for-the-badge&logo=googlechrome&logoColor=black" alt="Product website: beatbyte.celox.io"/></a>
<a href="https://beatbyte.celox.io/download"><img src="https://img.shields.io/badge/download-for%20your%20platform-e040fb?style=for-the-badge&logo=github&logoColor=white" alt="Download the newest build for your platform"/></a>
<br/>
<a href="docs/bridge-bulk-import.md"><img src="https://img.shields.io/badge/bridge%20charts-archived%20import-ff6b1a?style=for-the-badge&logo=musicbrainz&logoColor=white" alt="Bridge import: community guitar charts in bulk through the Encore API"/></a>
<a href="docs/tracks/README.md"><img src="https://img.shields.io/badge/track%20collection-every%20song%20with%20its%20chart-ffd940?style=for-the-badge&logo=applemusic&logoColor=black" alt="Track collection: every song in the library with length, BPM, note counts and a density chart"/></a>

<a href="CHANGELOG.md"><img src="https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2Fpepperonas%2Fbeatbyte%2Fmain%2FCargo.toml&query=%24.workspace.package.version&prefix=v&label=version&color=ffd940&style=for-the-badge&logo=rust&logoColor=black" alt="Current version, read live from Cargo.toml"/></a>
<a href="#development"><img src="https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fpepperonas%2Fbeatbyte%2Fmain%2Fdocs%2Fbadges%2Floc.json&style=for-the-badge&logo=github&logoColor=white" alt="Lines of code, recounted by CI on every push"/></a>
<br/>
<a href="https://github.com/pepperonas/beatbyte/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/pepperonas/beatbyte/ci.yml?branch=main&style=for-the-badge&logo=githubactions&logoColor=white&label=main" alt="CI status of main, live"/></a>
<a href="https://github.com/pepperonas/beatbyte/commits/main"><img src="https://img.shields.io/github/commits-since/pepperonas/beatbyte/latest?include_prereleases&style=for-the-badge&logo=git&logoColor=white&color=e040fb&label=commits%20since%20release" alt="Commits on main since the latest release, live"/></a>
<a href="https://github.com/pepperonas/beatbyte/commits/main"><img src="https://img.shields.io/github/last-commit/pepperonas/beatbyte/main?style=for-the-badge&logo=github&logoColor=white&color=8fe3ff&label=last%20push" alt="Time of the last commit on main, live"/></a>

### Status

[![CI](https://github.com/pepperonas/beatbyte/actions/workflows/ci.yml/badge.svg)](https://github.com/pepperonas/beatbyte/actions/workflows/ci.yml)
[![Release Build](https://github.com/pepperonas/beatbyte/actions/workflows/release.yml/badge.svg)](https://github.com/pepperonas/beatbyte/actions/workflows/release.yml)
[![Latest Release](https://img.shields.io/github/v/release/pepperonas/beatbyte?include_prereleases&sort=semver)](https://github.com/pepperonas/beatbyte/releases)
[![Release Date](https://img.shields.io/github/release-date-pre/pepperonas/beatbyte)](https://github.com/pepperonas/beatbyte/releases)
[![Downloads](https://img.shields.io/github/downloads/pepperonas/beatbyte/total)](https://github.com/pepperonas/beatbyte/releases)
[![Last Commit](https://img.shields.io/github/last-commit/pepperonas/beatbyte)](https://github.com/pepperonas/beatbyte/commits/main)
[![Commit Activity](https://img.shields.io/github/commit-activity/m/pepperonas/beatbyte)](https://github.com/pepperonas/beatbyte/commits/main)
[![Issues](https://img.shields.io/github/issues/pepperonas/beatbyte)](https://github.com/pepperonas/beatbyte/issues)
[![Closed Issues](https://img.shields.io/github/issues-closed/pepperonas/beatbyte?color=blue)](https://github.com/pepperonas/beatbyte/issues?q=is%3Aissue+is%3Aclosed)
[![Pull Requests](https://img.shields.io/github/issues-pr/pepperonas/beatbyte)](https://github.com/pepperonas/beatbyte/pulls)
[![Stars](https://img.shields.io/github/stars/pepperonas/beatbyte?style=flat)](https://github.com/pepperonas/beatbyte/stargazers)
[![Forks](https://img.shields.io/github/forks/pepperonas/beatbyte?style=flat)](https://github.com/pepperonas/beatbyte/network/members)
[![Watchers](https://img.shields.io/github/watchers/pepperonas/beatbyte?style=flat)](https://github.com/pepperonas/beatbyte/watchers)
[![Contributors](https://img.shields.io/github/contributors/pepperonas/beatbyte)](https://github.com/pepperonas/beatbyte/graphs/contributors)
[![Repo Size](https://img.shields.io/github/repo-size/pepperonas/beatbyte)](https://github.com/pepperonas/beatbyte)
[![Code Size](https://img.shields.io/github/languages/code-size/pepperonas/beatbyte)](https://github.com/pepperonas/beatbyte)
[![Top Language](https://img.shields.io/github/languages/top/pepperonas/beatbyte)](https://github.com/pepperonas/beatbyte)
[![Maintained](https://img.shields.io/badge/maintained-yes-brightgreen)](https://github.com/pepperonas/beatbyte/commits/main)
[![PRs Welcome](https://img.shields.io/badge/PRs-welcome-brightgreen)](CONTRIBUTING.md)

### Quality

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![SemVer](https://img.shields.io/badge/versioning-SemVer-blue)](CHANGELOG.md)
[![Keep a Changelog](https://img.shields.io/badge/changelog-Keep%20a%20Changelog-E05735)](CHANGELOG.md)
[![Conventional Commits](https://img.shields.io/badge/commits-Conventional-FE5196)](https://www.conventionalcommits.org/)
[![Tests](https://img.shields.io/badge/tests-2390%20passing-brightgreen)](#testing)
[![Clippy](https://img.shields.io/badge/clippy-%E2%80%91D%20warnings-brightgreen?logo=rust)](Cargo.toml)
[![rustfmt](https://img.shields.io/badge/style-rustfmt-orange?logo=rust)](Cargo.toml)
[![Rustdoc](https://img.shields.io/badge/public%20API-documented-blue)](Cargo.toml)
[![Unsafe](https://img.shields.io/badge/unsafe-1%20audited%20block-yellow)](crates/beatbyte-game/src/lib.rs)
[![Deterministic](https://img.shields.io/badge/engine-deterministic-blueviolet)](#how-your-music-becomes-a-playable-track)
[![Autopilot](https://img.shields.io/badge/releases-autopilot%20verified-success)](#testing)
[![ADRs](https://img.shields.io/badge/decisions-24%20ADRs-lightgrey)](docs/decisions/README.md)
[![MSRV](https://img.shields.io/badge/MSRV-1.95-orange?logo=rust)](Cargo.toml)
[![Harnesses](https://img.shields.io/badge/harness%20switches-56-success)](docs/development/harness.md)
[![Achievements](https://img.shields.io/badge/achievements-300-ffd940)](docs/achievements.md)
[![Docs pages](https://img.shields.io/badge/documentation-114%20pages-blue)](docs/)
[![Docs](https://img.shields.io/badge/docs-architecture%20%C2%B7%20ADRs%20%C2%B7%20specs-blue)](docs/)
[![Design System](https://img.shields.io/badge/UI-one%20design%20kit-blueviolet)](docs/ui/design-system.md)
[![3D Stage](https://img.shields.io/badge/3D%20stage-documented-blueviolet)](docs/ui/3d-stage.md)
[![Chart Format](https://img.shields.io/badge/chart%20format-v1%20documented-blue)](docs/chart-format/chart-format-v1.md)
[![Docs Enforced](https://img.shields.io/badge/docs-drift%20tested-brightgreen)](apps/beatbyte/tests/docs_stay_true.rs)
[![Doc Tests](https://img.shields.io/badge/doc%20examples-compiled%20%26%20run-blue)](crates/beatbyte-chart/src/lib.rs)
[![Versioning](https://img.shields.io/badge/version-bumped%20per%20change-blue)](CHANGELOG.md)
[![Determinism](https://img.shields.io/badge/charts-reproducible-blueviolet)](docs/audio/analysis.md)
[![Dependencies](https://img.shields.io/badge/runtime%20deps-Rust%20crates%20only-informational)](Cargo.toml)
[![Telemetry](https://img.shields.io/badge/telemetry-local%20only%2C%20never%20uploaded-brightgreen)](#legal)
[![Network](https://img.shields.io/badge/network-lyrics%20%2B%20community%20charts%20on%20request%20%2B%20opt--in%20room%20lights%20(LAN)-brightgreen)](#legal)
[![Build](https://img.shields.io/badge/build-one%20command-success)](#building-from-source)

### Tech

<a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white" alt="Rust"/></a>
<a href="https://bevy.org/"><img src="https://img.shields.io/badge/Bevy%200.19-232326?style=for-the-badge&logo=bevy&logoColor=white" alt="Bevy 0.19"/></a>
<a href="https://wgpu.rs/"><img src="https://img.shields.io/badge/wgpu-Metal%20%C2%B7%20Vulkan%20%C2%B7%20DX12-005A9C?style=for-the-badge&logo=webgpu&logoColor=white" alt="wgpu: Metal, Vulkan, DirectX 12"/></a>
<a href="crates/beatbyte-ml"><img src="https://img.shields.io/badge/ONNX-local%20models-005CED?style=for-the-badge&logo=onnx&logoColor=white" alt="ONNX: the learned features run locally"/></a>
<a href="crates/beatbyte-telemetry"><img src="https://img.shields.io/badge/SQLite-gameplay%20store-003B57?style=for-the-badge&logo=sqlite&logoColor=white" alt="SQLite: the local gameplay store"/></a>
<a href="https://ffmpeg.org/"><img src="https://img.shields.io/badge/FFmpeg-imports-007808?style=for-the-badge&logo=ffmpeg&logoColor=white" alt="FFmpeg: used for community chart imports"/></a>
<a href="https://github.com/pepperonas/beatbyte/actions"><img src="https://img.shields.io/badge/GitHub%20Actions-3%20platforms-2088FF?style=for-the-badge&logo=githubactions&logoColor=white" alt="GitHub Actions builds for three platforms"/></a>


[![Rust](https://img.shields.io/badge/Rust-1.95%2B-orange?logo=rust)](https://www.rust-lang.org/)
[![Edition](https://img.shields.io/badge/edition-2024-orange?logo=rust)](Cargo.toml)
[![Bevy](https://img.shields.io/badge/Bevy-0.19-blueviolet)](https://bevy.org/)
[![Audio](https://img.shields.io/badge/audio-rodio%20%2B%20Symphonia-9cf)](crates/beatbyte-audio)
[![USB](https://img.shields.io/badge/guitar%20driver-libusb%20(rusb)-9cf)](crates/beatbyte-game/src/xplorer.rs)
[![Workspace](https://img.shields.io/badge/workspace-16%20crates-informational)](#development)
[![Toolchain](https://img.shields.io/badge/build%20deps-Rust%20only-informational)](#building-from-source)
[![Made with Rust](https://img.shields.io/badge/made%20with-%F0%9F%A6%80%20Rust-red)](https://www.rust-lang.org/)

### Platforms

[![macOS](https://img.shields.io/badge/macOS-DMG%20%2B%20portable-black?logo=apple)](https://github.com/pepperonas/beatbyte/releases)
[![Windows](https://img.shields.io/badge/Windows-portable%20zip-0078D6)](https://github.com/pepperonas/beatbyte/releases)
[![Linux](https://img.shields.io/badge/Linux-AppImage%20%2B%20portable-FCC624?logo=linux&logoColor=black)](https://github.com/pepperonas/beatbyte/releases)
[![Apple Silicon](https://img.shields.io/badge/arch-arm64-lightgrey?logo=apple)](https://github.com/pepperonas/beatbyte/releases)
[![Intel](https://img.shields.io/badge/arch-x86__64-lightgrey)](https://github.com/pepperonas/beatbyte/releases)

### Gameplay

[![Players](https://img.shields.io/badge/players-1%E2%80%934%20local-ff69b4)](#features)
[![Lanes](https://img.shields.io/badge/lanes-5-blue)](#features)
[![Difficulties](https://img.shields.io/badge/difficulties-4-blue)](#features)
[![Audio Formats](https://img.shields.io/badge/your%20music-WAV%20%C2%B7%20OGG%20%C2%B7%20FLAC%20%C2%B7%20MP3%20%C2%B7%20M4A-blue)](#how-your-music-becomes-a-playable-track)
[![Keyboard](https://img.shields.io/badge/input-keyboard-9cf)](#controls)
[![Gamepad](https://img.shields.io/badge/input-gamepad-9cf)](#controls)
[![Guitar](https://img.shields.io/badge/input-guitar%20controller-9cf)](#supported-guitars--controllers)
[![X-plorer](https://img.shields.io/badge/X%E2%80%91plorer-native%20driver-success)](#supported-guitars--controllers)
[![Calibration](https://img.shields.io/badge/latency-in%E2%80%91game%20calibration-blueviolet)](#controls)
[![Editor](https://img.shields.io/badge/chart%20editor-built%E2%80%91in-blueviolet)](#features)
[![Themes](https://img.shields.io/badge/stage%20themes-6-blueviolet)](#features)
[![Colorblind](https://img.shields.io/badge/colorblind-safe%20by%20default-brightgreen)](#features)
[![Stage](https://img.shields.io/badge/stage-3D%20concert%20venue-blueviolet)](#features)
[![Songs](https://img.shields.io/badge/songs-bring%20your%20own-blue)](#how-your-music-becomes-a-playable-track)
[![Import](https://img.shields.io/badge/import-drag%20%26%20drop-blue)](#how-your-music-becomes-a-playable-track)
[![Mouse](https://img.shields.io/badge/menus-mouse%20%C2%B7%20keys%20%C2%B7%20pad-9cf)](#controls)
[![Rebindable](https://img.shields.io/badge/bindings-fully%20rebindable-9cf)](#controls)
[![Motion](https://img.shields.io/badge/stage%20motion-reducible-brightgreen)](#features)
[![Saves](https://img.shields.io/badge/saves-local%20JSON-brightgreen)](#legal)
[![Accounts](https://img.shields.io/badge/accounts-none%20required-brightgreen)](#legal)
[![Offline](https://img.shields.io/badge/offline-plays%20without%20a%20network-brightgreen)](#legal)
[![DRM](https://img.shields.io/badge/DRM-free-brightgreen)](#legal)
[![Assets](https://img.shields.io/badge/assets-100%25%20original%20%2F%20CC0%20%2F%20OFL-brightgreen)](#legal)

### Just for fun

[![One more song](https://img.shields.io/badge/one%20more%20song-always-ff69b4)](#features)
[![Overstrums](https://img.shields.io/badge/autopilot%20overstrums-0-brightgreen)](#testing)
[![Strum](https://img.shields.io/badge/strum-%F0%9F%8E%B8%20harder-ff6b1a)](#controls)
[![Crowd](https://img.shields.io/badge/crowd-going%20wild-blueviolet)](docs/ui/3d-stage.md)
[![Hype](https://img.shields.io/badge/hype-2x%20points-e040fb)](#features)
[![Rock meter](https://img.shields.io/badge/rock%20meter-in%20the%20green-2ea44f)](#features)
[![Coffee](https://img.shields.io/badge/fuelled%20by-%E2%98%95%20and%20distortion-6f4e37)](https://github.com/pepperonas/beatbyte/graphs/contributors)

### Support

[![Donate](https://img.shields.io/badge/Donate-PayPal-00457C?logo=paypal&logoColor=white)](https://www.paypal.com/donate/?business=martin.pfeffer%40celox.io)
[![Review](https://img.shields.io/badge/Review%20celox.io-on%20Google%20Maps%20%E2%AD%90-4285F4?logo=googlemaps&logoColor=white)](https://g.page/r/CXgdRV3QysvxEBM/review)

</div>

---

BeatByte is an original, open-source rhythm game in the classic five-lane guitar
tradition — rebuilt from scratch in **Rust** and **Bevy**. Round glossy
gems and HDR bloom on a 3D concert stage, with a live venue behind the
neck.
Drop in your own music, let BeatByte analyze it
and generate a playable chart, then shred it solo or with up to four players on
one machine.


> **Status: all thirteen build milestones complete** — playable solo or
> with friends, themed, packaged for all three platforms. 0.x versions
> until the tuning settles; see the [roadmap](#roadmap).

## A tour

<p align="center">
  <img src="docs/media/mockup-gameplay.png" alt="BeatByte in play on a laptop: the five-lane neck running into a 3D concert stage with moving heads, PA stacks, a band and a dancing crowd; Hype running at double points with lightning over the crowd" width="100%"/>
</p>

*A community chart of "Heroes" on Expert with Hype running: double points,
lightning over the crowd, the hit flame on the green fret. The band plays
on the riser, the crowd moves to the song, and the PA monitors show the
level of what you are hearing. Every lane has its own gem shape, so colour
is never the only signal.*

<p align="center">
  <img src="docs/media/mockup-starpower.png" alt="A star-power phrase: star-shaped notes on a purple neck heading for the hit line" width="100%"/>
</p>

*Star-shaped notes mark a phrase. Land all of it and the room flashes
white and the Hype tube fills; spend the tube for double points.*

<p align="center">
  <img src="docs/media/mockup-browser.png" alt="The song browser: one list of every song with the SHOW, SORT and ACTIONS chips, the selected song's difficulty, version and ratings, and behind it a search with no match offering to fetch the song online" width="100%"/>
</p>

*One list, one search. **SHOW** narrows it to community charts, game rips
or your own imports; each song's versions are named in plain words
(COMMUNITY 1, RIP 1). A search with no match offers to fetch the song:
BeatByte fetches a recording and charts its audio with the installed local
song-chart pipeline. Existing community and game-rip versions remain playable.*

<p align="center">
  <img src="docs/media/mockup-actions.png" alt="The action menu, grouped into Play, This song, Library, Edit, Help and Danger, each tool with its key; behind it the ALL KEYS page for keyboard and pad" width="100%"/>
</p>

*Tab (or the pad's orange fret) opens every tool for the selected song,
grouped, each with its key. F1 lists every key there is, for keyboard,
pad and guitar.*

<p align="center">
  <img src="docs/media/mockup-results.png" alt="The results screen after a full combo: S rank, 100 percent accuracy, every note perfect, rating chips for the song, the chart and the lyrics; behind it the YOU ROCK finale" width="100%"/>
</p>

*After the last note: rank, accuracy, timing, streak, and three ratings
(song, chart, lyrics) that the browser remembers.*

<sub>The pictures are the game's own frames, taken by its screenshot
harness from the current build and set into mockups drawn in CSS:
`tools/mockups/shoot.sh` takes the frames, `tools/mockups/render.sh` lays
them out. No lyrics are shown, because the words belong to their
writers.</sub>

## Features

- 🎸 **Classic five-lane gameplay** — single notes, chords, sustains,
  hammer-ons/pull-offs, combos, multipliers and the Hype meter
- ♿ **Colorblind-safe by default** — every lane has a distinct gem
  shape on notes and receptors; a Stage Motion setting stills the
  backdrop for reduced motion
- 🎵 **Bring your own music** — WAV / OGG / FLAC / MP3 / M4A; drop generated
  charts into `songs/` and they appear in the browser — or drop a
  **folder** onto the window and BeatByte watches it for new tracks
  (duplicates skipped by content hash; in-game deletes stay deleted)
- 👀 **See how hard a song is before you play it** — rest the cursor on a
  song in the browser for about a second and, while its hook plays, the
  panel shows its notes on a small highway scrolling in step with the
  music, the density of the whole song lit up to where the preview stands,
  and its average and peak notes per second — for the selected difficulty.
  Arrowing through the list reads nothing, so the list stays instant
- 🔎 **Add a song by name** — `Ctrl+D` in the browser (or ADD A SONG in its action menu), type it and
  press `Enter` (`Esc` cancels): BeatByte finds and fetches a recording with
  `yt-dlp`, then imports its audio through the installed local song-chart
  pipeline. Optionally a model helps choose the recording — see
  [what leaves your machine](#what-leaves-your-machine).
- 🎤 **Live karaoke lyrics** — `Ctrl+L` in the browser (FETCH LYRICS in its action menu) and BeatByte
  looks the track up in lrclib's open catalogue (anonymous, no
  account, only artist and title leave the machine), or drop your own
  `.lrc` beside the song. The words sing along above the highway on
  the same clock the notes fall on, with a per-glyph karaoke fill and
  a highlight behind the passage being sung. With the optional local
  aligner (`beatbyte-cli align`, build feature `ml`) the fill follows
  the song letter by letter: each line appears a lead-in early, ends
  when its last word does, the word being sung steps to white, and a
  long instrumental gap counts down four pulses on the beat. Sources
  drift per song — the pause menu carries a lyric offset saved beside
  the song. The aligner runs from inside the game: download the model
  once from SETTINGS, then `Ctrl+K` on a song in the browser (ALIGN LYRICS). It is
  [measured against published ground
  truth](docs/lyrics/evaluation.md), honestly: with the line stamps a
  source normally carries, not one of 79 corpus songs is misplaced and
  the average onset error is 0.64 s; without any stamps it still loses
  one song in four to long instrumental passages
- 🤖 **Automatic chart generation** — BPM & onset analysis turns any song
  into a playable chart across four difficulties (playable, not perfect —
  the built-in editor is the correction pass)
- ✏️ **Chart editor** — mouse and keyboard, waveform and beat grid with
  snap, loop and slow playback, clipboard, star-power phrases, warnings,
  undo/redo per difficulty, a playtest in the real highway, and saves
  that never overwrite: every save is a new, hand-marked chart version
- 👾 **A stage, not a backdrop** — round glossy gems and HDR bloom on a
  3D concert venue with real spotlights and shadows, full PA stacks, an
  LED wall and a crowd of people dancing to the song across six themes;
  every asset generated or openly licensed
- ⚡ **The moment a star-power phrase lands** — play every note of a
  marked phrase and the room answers: the neck takes the energy in,
  all twelve ceiling heads flash white at once, and a short white
  flash catches the picture — one impulse on one clock, gone inside
  half a second. Under REDUCED FLASHING the full-screen flash is
  absent rather than dimmer and the ceiling swells once instead of
  pulsing, with the neck's glow carrying the moment; the
  effect-intensity slider scales all of it
- 🕹️ **Controllers** — keyboard, gamepads and guitar-style controllers,
  fully remappable in-game; a controller unplugged mid-song pauses the
  song and, plugged back in, hands the same player their seat back
- 👥 **Local multiplayer** — 2–4 players, versus and co-op, split highways
- ⏱️ **Serious timing** — deterministic judgment engine, reconciled song
  clock, in-game latency calibration, and a separate video offset that
  shifts only where notes are drawn, never when they judge
- 🎓 **Practice mode** — slow a song to 50–100 % and loop any section
  from the pause menu, without touching the judged difficulty (practice
  runs never overwrite records)
- ♿ **Accessibility** — reduced flashing, an effect-intensity slider,
  a UI-scale multiplier and a high-contrast mode, beside the existing
  motion and particle toggles
- 🔊 **A menu that answers** — every screen speaks keyboard *and*
  gamepad (prompts follow the device in your hand), navigation is
  remappable, and UI feedback is procedural sound events
- 📈 **Players and their history** — a local roster, every run filed
  under whoever is playing, and six views of one player over time and
  against the others, drawn in the game's own hand rather than by a
  plotting library
- 🏅 **Three hundred achievements** — ten categories, thirty-four of
  them secret; tier filter and category progress on the overview.
  See [docs/achievements.md](docs/achievements.md)
- 🏆 **High scores**, persistent settings, procedural SFX — and an
  autopilot that must play every build flawlessly before release
- 🖥️ **Cross-platform** — macOS (.dmg), Windows (portable), Linux
  (AppImage); WebAssembly on the horizon

## Supported Platforms

| Platform | Status |
|----------|--------|
| macOS (Apple Silicon & Intel) | ✅ primary target |
| Windows | ✅ primary target |
| Linux | ✅ primary target |
| Web (WASM) | 🔮 future |

## Supported Guitars & Controllers

BeatByte plays with a keyboard out of the box — but it is a guitar game
at heart, and it ships its own native guitar driver.

| Controller | Connection | Status |
|------------|------------|--------|
| **Guitar Hero X-plorer** (RedOctane, wired Xbox 360, USB `1430:4748`) | **built-in native driver** (userspace libusb — no kernel driver, no config) | ✅ **verified on real hardware** |
| Any controller your OS shows as a gamepad (Xbox, PlayStation, generic HID pads) | system gamepad support | ✅ works, fully remappable in-game |
| PS3 Guitar Hero / Rock Band guitars (USB dongle) | standard USB HID | 🟡 expected to work through the gamepad path + remapping — unverified |
| Xbox 360 **wireless** guitars | Xbox 360 Wireless Receiver + OS driver | 🟡 Windows/Linux where the OS exposes them; ❌ macOS (no driver exists) |
| Wii, PS4 and Xbox One (GH Live) guitars | Bluetooth / proprietary wireless | ❌ not supported |

**Why the X-plorer needs (and gets) special treatment:** it speaks the
Xbox 360 *vendor* protocol, not standard HID — macOS never shows it as
a game controller, so generic gamepad layers are blind to it. BeatByte
includes a userspace USB reader that claims the device, decodes its
20-byte interrupt reports and feeds them into the engine as a
first-class gamepad: green–orange frets, strum bar (d-pad), Start =
pause, Back = Hype, and the guitar's tilt axis = Hype. Whammy bends held sustain notes down by up to five semitones
and animates their tails; it does not change scoring. Verify any device on the
**INPUT TEST** screen in SETTINGS: five fret lamps, strum flash,
Hype lamp, a would-hit indicator that applies the active mode's
rule, and a live whammy meter with an optional test tone (`P`).

## Installation

**The easiest way:** [beatbyte.celox.io/download](https://beatbyte.celox.io/download)
hands you the newest build for your platform. The product page at
[beatbyte.celox.io](https://beatbyte.celox.io) lists every file with its
SHA-256.

Or grab a build from the
[Releases](https://github.com/pepperonas/beatbyte/releases) page:

- **macOS**: `BeatByte-<version>-<arch>.dmg` (or the portable tar.gz).
  The binaries are unsigned — right-click → Open on first launch.
- **Windows**: portable zip — unzip, run `beatbyte.exe`.
- **Linux**: `BeatByte-<version>-x86_64.AppImage` (`chmod +x`, run) or
  the portable tar.gz.

Or build from source (below).

## How Your Music Becomes a Playable Track

**BeatByte ships with no songs at all** — the first launch shows an
empty browser that says so. Drop audio files onto the window (or use
`beatbyte-cli`) and BeatByte turns them into charts — locally,
deterministically, no cloud. The pipeline, in order:

1. **Import** — dropped files are checked against the supported
   extensions (`.wav .ogg .flac .mp3 .m4a`), queued as a batch (with an
   animated progress panel), de-duplicated, and copied into the data directory's
   `songs/imported/<sanitized-name>/`. Your files never leave your
   machine and are never committed anywhere.
2. **Decode** — [rodio](https://github.com/RustAudio/rodio) with
   [Symphonia](https://github.com/pdeljanov/Symphonia) decoders opens
   the file (for `.m4a`: the ISO-MP4 demuxer + AAC codec), downmixes to
   mono `f32` at the file's native sample rate. Analysis decodes at most
   20 minutes into memory (a deliberate cap — untrusted input);
   playback later *streams* from disk instead.
3. **Onset detection** — a from-scratch spectral-flux pipeline:
   STFT → log-compressed magnitude spectra → half-wave-rectified flux →
   adaptive median threshold → local-maximum peak picking. Every stage
   is a pure function over sample buffers.
4. **Tempo & beat grid** — BPM from the autocorrelation of the flux
   envelope, weighted by a log-normal prior around 120 BPM (to pick the
   right tempo octave), refined with parabolic interpolation for
   sub-BPM resolution; the beat grid is then phase-fitted so beats land
   on actual onsets.
5. **Melody extraction** — the Guitar-Hero-style layer: harmonic/
   percussive separation (HPSS median filtering) isolates the tonal
   layer, per-frame pitch salience over a semitone grid (register-
   weighted toward the lead) is tracked into a contour by dynamic
   programming, and stable runs become **melody notes with their true
   start, end and pitch**.
6. **Master chart** — one authored truth per song, the official-
   charting workflow: melody notes drive placement (lanes follow the
   riff's pitch contour, green low → orange high; onsets fill the
   percussive rest), and a held tone becomes a **sustain of its real
   held length**, trimmed by the tempo-scaled trailing gap the
   charting community standardized. While a strong melody note is
   held, the lead owns the highway — no drum hits stacked on top.
7. **Difficulty derivation** — Easy/Medium/Hard/Expert are
   *derivations of the same master* (thinning by strength and
   spacing, lane remap onto 3/4/5 lanes, per-difficulty HOPO and
   chord rules) — so a note you learned on Easy sits on the same
   lane on Expert. Same audio in → the same chart out; there is no
   randomness anywhere. (Reproducible **per platform**: identical on
   a given machine and build, every time. Not across platforms —
   generation runs through `ln`, `exp` and trigonometry, libm
   implementations differ in their last bits, and a threshold
   comparison can resolve the other way as a result. Measured, not
   assumed: of the two synthesized reference tracks the regression
   tests are built on, one generates the same chart on macOS and
   Linux and the other does not.
   `apps/beatbyte/tests/rock_is_unchanged.rs` records a fingerprint
   per platform and says so.)
8. **Validation** — charts are treated as untrusted input even though
   we just generated them: BPM clamped to 20–400, size caps, path
   traversal and Windows-drive rejection.
9. **Play (and correct)** — the song appears in the browser with all
   four difficulties. Generated charts are *playable, not perfect* —
   the built-in editor is the correction pass.

Full walkthrough: [docs/importing-songs.md](docs/importing-songs.md) ·
analysis details: [`docs/audio/`](docs/audio/).

### …and how playing it improves the next chart

A generated chart is a guess about a song. BeatByte records what
actually happened when it was played — which note, how far off, what
the player pressed, how the engine read it, how it ended — into a
**local, versioned event store**
([ADR-0018](docs/decisions/ADR-0018-gameplay-telemetry-store.md)), and
beside each chart it keeps what the analysis said at each of its
notes. Those two together make questions answerable that no score
screen can answer: which notes of this chart version are missed far
more than the rest, whether generator v18 actually beat v17 on
comparable songs, whether a controller's inputs reach the engine at
all, whether you land consistently early.

**That is a data foundation, not an AI that learns you.** The game
never reads the store back to decide anything; nothing automatically
rewrites a chart, a score or a difficulty. `beatbyte-cli telemetry`
turns the recording into evidence, and a person decides what to do
with it — which, per
[ADR-0011](docs/decisions/ADR-0011-adaptive-charting.md), is to design
a new chart **version** beside the old one and let the ear judge it.

It stays on your machine. Nothing is uploaded, no microphone audio is
kept, and the only keys recorded are the ones BeatByte itself is bound
to. `TELEMETRY` in Settings turns it down, or off.

## Building from Source

Requirements: [Rust](https://rustup.rs/) 1.95 or newer. That's it — no
Python, no Node.js.

```bash
git clone https://github.com/pepperonas/beatbyte.git
cd beatbyte
cargo run --release -p beatbyte
```

On Linux you additionally need Bevy's system dependencies:

```bash
sudo apt-get install libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev
```

## Running the Game

**The one command**, from the repository root:

```bash
cargo run --release -p beatbyte
```

That builds what has changed and starts the game. Use `--release`: the
debug profile is playable but noticeably less smooth.

### Starting it again without a rebuild

Once built, launch the binary directly and skip Cargo entirely — it
finds its assets by walking up from its own location, so it starts from
anywhere:

```bash
cargo build --release -p beatbyte     # once, after code changes
./target/release/beatbyte             # every time after that
```

**Start it from the repository root** even so. The repository's own
`songs/` folder is read relative to the working directory, so launching
from elsewhere silently drops the charts kept there — measured on this
repository: nine songs from the root, four from `/tmp`. Songs you
imported in-game are unaffected; they live in an absolute path (below).

On macOS, wrap long sessions so the display cannot sleep out from under
the window (a sleeping display closes it and ends the run):

```bash
caffeinate -dis ./target/release/beatbyte
```

### Useful switches for a manual run

| Command | What it does |
|---------|--------------|
| `BEATBYTE_WINDOW=1280x800 ./target/release/beatbyte` | Pin the window size |
| `BEATBYTE_FPS=1 ./target/release/beatbyte` | Print median and 99th-percentile frame time every five seconds |
| `BEATBYTE_SMOKE_TEST=1 ./target/release/beatbyte` | Boot to the menu and exit 0 — a four-second check that the build is sound |

The full list, including the automated harnesses, is in
[the harness reference](docs/development/harness.md).

### Once it is running

Arrow keys (or `WASD`) and `Enter` move through the menus (the mouse works too);
`A S D F G` are the frets, `Space` or a **left click** strums, `Esc`
pauses, `M` mutes.
[Controls in full](#controls).

Your settings and imported songs live outside the repository, so they
survive a `cargo clean` and a fresh clone:

| | macOS | Linux | Windows |
|---|---|---|---|
| Settings | `~/Library/Application Support/beatbyte/settings.json` | `~/.config/beatbyte/settings.json` | `%APPDATA%\beatbyte\settings.json` |
| Imported songs | `~/Library/Application Support/beatbyte/songs/` | `~/.local/share/beatbyte/songs/` | `%APPDATA%\beatbyte\songs\` |

The imported songs can live somewhere else — an external drive, for
instance: **SETTINGS > LIBRARY** picks the folder and moves the library
there, every file verified by checksum before the game switches over;
the old copy is deleted only when you confirm it. If that drive is not
plugged in, the game says so and imports nothing rather than filling
the internal disk instead.

In practice:

- **Pick an empty folder.** Make a new one on the drive (say
  `BeatByte/songs`) and choose that. A folder that already holds other
  things is refused, so the library is never mixed into them. A
  Finder `.DS_Store` does not count.
- **The folder dialog can open behind the game window.** If nothing
  appears after ENTER, look for it with Cmd-Tab.
- **You can keep playing while it copies.** The row shows how far it
  is; the game switches over only after the last pass, and a song you
  played meanwhile is carried over by that pass.
- **Play from the new place before deleting the old copy.** The old
  copy stays until you confirm, and even then only files that are
  still exactly what was copied are removed.

Existing charts in the repository's `songs/` folder are read when the game
starts from the repository root. New imports use the selected library
destination.

## Development

```bash
cargo run -p beatbyte        # run the game (dev profile)
cargo test --workspace       # run all tests
cargo fmt --all              # format
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

The repository is a Cargo workspace:

| Crate | Purpose |
|-------|---------|
| `beatbyte-core` | Domain model: timing, notes, scoring, rules. Engine-free. |
| `beatbyte-chart` | Versioned chart format, serialization, validation. |
| `beatbyte-audio` | Decoding, playback, song clock, music analysis. |
| `beatbyte-game` | Bevy plugins: gameplay, rendering, UI, effects. |
| `beatbyte-cli` | `beatbyte` command line: analyze, generate, validate, review, read the telemetry store, re-level charts whose lower difficulties were copies, and `sync` the career between devices through a hub. |
| `beatbyte-editor` | The chart editor’s engine-free core: invertible edit operations (notes, HOPO, lengths, star-power phrases, empty difficulties) with undo/redo, musical time over the song's beat grid (bar:beat:tick, snap), and saving an edit as a new, hand-marked chart version. |
| `beatbyte-ml` | Local ML runtime (ADR-0013): a compiled-in registry of pinned models, a verified download store and a deterministic inference session. Linked only behind the `ml` feature; the default build never touches it. |
| `beatbyte-lyrics` | Word- and character-level karaoke timing: known lyric text force-aligned against the song's own audio (CTC Viterbi over `wav2vec2-base-960h` emissions, windowed and stitched), gated so it never ships worse than the line-level lyrics (per word, per line, and a verdict on the source's stamps), written as `words.json` beside the audio. Behind `ml`. |
| `beatbyte-meter` | Beats and **downbeats** from a local model: the *Beat This!* ONNX pair (ISMIR 2024, MIT) driven through `beatbyte-ml` — chunked keep-first over 30 s pieces, the reference peak picker, downbeats snapped onto beats — and the two policies by which a model's answer enters the analysis (its downbeats on the analyzer's grid, or its whole grid). Behind `ml`; without the models installed the analysis is exactly the analyzer's. |
| `beatbyte-poly` | Which notes were **struck together**, from a local model: Spotify's *Basic Pitch* ONNX (ICASSP 2022, Apache-2.0) driven through `beatbyte-ml` — the reference's two-second windows cut, stitched and drift-corrected, and its polyphonic note tracker without the step that invents unstruck notes. Behind `ml`; read only at authoring time, by the classic `chords` ingredient. |
| `beatbyte-telemetry` | Gameplay telemetry (ADR-0018): the versioned event history a played song leaves behind — session provenance, logical actions, judgments and outcomes as compact integer rows — the local SQLite store that keeps it, the queue and worker thread it is written through (never on the frame thread), the analytics that read it, and the import of the older per-session JSONL files. Engine-free. |
| `beatbyte-sync` | Two devices, one career (ADR-0021): the merge rules as pure functions — players (collisions from the old per-device counter, one person under two ids, a remap per side), the play log (union, each run once), best scores, achievements (earliest date), favourites and stars (the newest change per field, a cleared one included), settings (shared keys by newest change, device keys and the API key never), telemetry (which sessions to insert or replace) and the library (file by file, tombstones for deletions, two versions kept where both devices made one — no longer used by `beatbyte-cli sync` since 0.18.80: song files do not travel, each device publishes its track list instead). No I/O, no transport, no clock. |
| `beatbyte-library` | 122 | The document a song folder carries (ADR-0019): the one name a song keeps and what cannot change it — a rename, a move, a re-tag, a re-encode, a redesign; that a field the player edited is closed to every later refresh however authoritative, while an untouched one takes the stronger source and an empty one takes anything; that only a source which ESTIMATES may carry a confidence, and a nonsense one is dropped rather than stored because it reads exactly as authoritative as a real one; that absent is `None` and never `""`, `"Unknown"` or a release year of 0 — while `Unknown Mortal Orchestra` survives, which is why the placeholder list is matched whole and kept short; that `imported_at` is written once and no refresh may make a song look newly added, and that reading a song does not update it; and that a document from a newer build still reads, keeping the version it was written with so a migration can tell where it came from; and building a document from a folder without guessing — a chord counted as the ONE event the engine judges rather than as its rows (which is what keeps the count equal to the telemetry store's), a second pass over an unchanged folder writing nothing at all, the import moment taken from the folder rather than from the clock, the id kept across passes, and a folder with no loudness sidecar inventing no file facts — because no measurement is not a measurement of zero; and the index that makes a library queryable — that a rebuild from the documents reproduces it exactly (checked into an index that already held something else, because rebuilding into an empty one would pass even if the rebuild never cleared), that removing a song takes its genres and its charts with it, that the commission's queries really use their indexes rather than scanning, and that an older database survives a newer build; and how a recorded session finds its song — a chart hash is a fact and a title is a judgement, so the two are reported separately, and two songs of one name resolve to NEITHER rather than to whichever row came first; and the decision that lets a browser read a document instead of the chart beside it — a document written after its chart standing in for it, one written before it never doing so, a document that names a DIFFERENT file refused because a song folder is full of JSON that is not a chart and a sidecar described as a song would appear as a second copy of it, a document with no chart stats refused, an unreadable timestamp sending the reader to the chart because being slow is the harmless answer and being wrong is not, and the base chart counting as generation one on both sides, since a convention held by one and not the other fails silently; and the single rule for which file in a song folder is a chart, which the scanner and the migration now share; the file fingerprint naming the algorithm it used, so a later build cannot compare it with a stronger hash's and call every file changed; a fingerprint never erased by a pass that did not compute one, because every scan builds a document and almost none of them pay for one; a failed alignment NOT recorded as word-level (a words.json existing is not the same as it singing word by word); a file's own tags becoming the document under the override rule, and a file with no tags — which is every file in this library, 0 of 173 measured — leaving every field absent rather than inventing "Unknown" or a year of 0; what a document is missing told apart from what the background worker still owes it, which is ONE question and not "is it complete", because an incomplete song is the normal state here; and duplicate detection that knows a study twin from an accident BY ITS FOLDER rather than by its title, since the player may rename a song and one of them had been; and the measured features reaching the document with the version that produced them, a measurement that cannot tell TAKING AWAY an earlier estimate rather than letting it stand beside the new silence, and the player's own key surviving a measurement that disagrees; and the report a document makes of itself — every claim carrying WHERE it came from and a confidence only where the source estimates, a date that is the day it really was (leap day included, because a hand-rolled calendar breaks there), a chart described per difficulty, the analysis log naming its analyser and version, and above all that an ABSENT field produces no row and an empty section is not drawn, because the document exists to keep missing and known apart; and the cross-crate guard that the twin writer still names the same document file — a twin must not INHERIT it, since it carries the `song_id` every score and recorded session is keyed by, and the rule lives one crate down, which cannot import the constant without a cycle |
| `beatbyte-catalogue` | 14 | Asking a music catalogue what a song is, and refusing to believe it too easily: a real recorded response read as what it is — eight recordings, EVERY one scored 100, from 0 to 393 seconds — the song's own length picking the edit the score cannot, a song of another length matching NOTHING rather than the nearest, no length at all matching nothing at all (the score cannot tell an album version from a live take, so without length there is no evidence and a guess in a document looks like knowledge), an unlabelled recording beating a live take that sits a second nearer (a soft penalty got that wrong), a fallback match saying it is one, the album NOT being whatever release came first in the list, a dated original beating a dated compilation, a title that cannot become a query expression, and the rate limit being the service's rule rather than a caller's preference |
| `beatbyte-encore` | 26 | A finished community chart for a song added by name (ADR-0025), and refusing the wrong one: two real recorded catalogue answers read as what they are — for *Kryptonite* the community chart first and both game rips kept as fallbacks, the rip without open notes before the one with; for *Africa* only covers, so nothing fits and the line says why — the artist deciding between two songs of one name and no artist meaning no match at all, a title matching without its brackets, its "The" or its punctuation, a cover, live take or remix refused unless the title asked for it, an Expert part, no modchart and a song's length (and the recording's, within the larger of 20 s and 10 %), the order community before rip then no video, no open notes, fewer issues, more levels; the rip rule a studio or a pack that IS a game and not a community pack naming one; a game named from its pack or its studio; more than 5 % open notes refusing a chart; an md5 that is not one never becoming a URL; a package round-tripping across the 256-byte cycle, an unsafe or unknown file name skipped, a cut or lying package refused, entries naming the same bytes three times refused before anything is copied, a folder with a `song.ini` that no value can smuggle a line into; and the search sending the song and nothing else; and, ignored by default because it needs the network, the real catalogue answering and its best package decoding |
| `apps/beatbyte` | The shippable game binary. |

Architecture decisions are documented as ADRs in
[`docs/decisions/`](docs/decisions/). Start with
[ADR-0001](docs/decisions/ADR-0001-rust-and-bevy.md). Every menu with a
row cursor runs on one renderer with its rows as a typed table —
[`docs/ui/menu-system.md`](docs/ui/menu-system.md) has the recipes for a
new setting and a new list screen.

## Controls

*Default mapping — every game action and the menu navigation are remappable on the CONTROLS screen.*

| Action | Keyboard |
|--------|----------|
| Frets 1–5 | `A` `S` `D` `F` `G` |
| Strum | `Space` (or `↑`/`↓`, or the **primary mouse button**) |
| Hype (special) | `Enter`; an X-plorer tilt or four adjacent frets also activates it |
| Whammy | X-plorer whammy bar: bends held sustain notes down; currently affects the song mix |
| Left-handed | On **PLAYERS**, `←` on a player turns their guitar over, `→` turns it back (`H` or the HAND chip toggles). Their highway is mirrored — green on the right — and `A`…`G` follow the picture (`A` plays the lane at the left of the screen); a guitar controller's frets keep their colours |
| Pause | `Esc` (guitar or pad: Start). The menu opens on RESUME, RESTART SONG and QUIT SONG: strum or arrows choose, green or `Enter` confirms, red or `Esc` resumes; `Q` quits too |
| Mute / unmute all audio | `M` (or click the corner badge) |
| Debug overlay during a song (frame rate large, then a table: song clock and drift, frame time, the difficulty each player is on, per-player judgment state, fret heat, settings) | `L` (or `` ` ``, the key left of `1`) |
| Menus | arrows or `W A S D` + `Enter`/`Space` confirm, `Esc` back, `Tab`/`Shift+Tab` cycle — or the **mouse** (hover, click, wheel, right-click = back). Navigation is remappable on the CONTROLS screen; `Enter`/`Esc` always work |
| Song browser | **Type to search** — every letter goes straight into the fuzzy search (every typed word must match a word of title, artist or genre; case, accents and apostrophes ignored, a typo per word forgiven; best match first), `Backspace` erases, `Esc` clears it and a second `Esc` leaves · one row per **song**: its versions are chips in the panel beside the list, named in words — COMMUNITY 1, RIP 1, YOUR IMPORT — `Shift+←/→` or a click picks one, the one played last is preselected · a search that matches nothing offers the typed name online: `Enter` (or the green fret, or a click on the line) adds it as ADD A SONG would, and songs asked for while one is on its way wait in line (up to five) · **SHOW** (chip, `Ctrl`/`Cmd+O`, or the action menu) narrows the list to community charts, game rips or your own imports; a family shows when one of its versions passes, and only those versions are offered; it is back on ALL every time the game starts · `←/→` or a click on a chip picks the difficulty; the panel shows notes, rating and your best on every difficulty · `Enter` (on a pad `A`, on a guitar the green fret) plays · `Page Up/Down`, `Home/End` jump · **`Tab` (or ACTIONS; on a pad or guitar the orange fret / `LB` or `Select`) opens every tool**, grouped under PLAY, THIS SONG, LIBRARY, EDIT, HELP and DANGER, each also on `Ctrl`/`Cmd` + its letter (the menu names the key your machine uses), `F1` shows **every key on one page**: edit chart `E`, song info `I`, fetch lyrics `L` (asking the catalogue about a track of THIS length), align them `K` (needs the model from SETTINGS; again cancels), switch revision, taste test `T`, queue `Q` / play the queue `P`, **add a song by name** `D` (needs `yt-dlp`; SETTINGS → AI SEARCH lets a model help pick the recording), sort `S` — by track, artist, length or favourite (`Ctrl+R` reverses), delete `Ctrl+Backspace` (a dialog asks, KEEP IT preselected; `Y` or the DELETE row answers) · **favourites and stars**: the star beside the title (or `Ctrl`/`Cmd+F`) makes the song a favourite, marked in the list; 0–5 stars for the song, for this version's chart and for the lyrics — click a star (the one already set clears it), or `Ctrl`/`Cmd+↑/↓` picks a line and `Ctrl`/`Cmd+0`–`5` sets it; per player, and synced between devices |

Verify any device on the **INPUT TEST** screen (SETTINGS): fret
lamps, strum flash, Hype lamp, and a would-hit indicator for the
active mode (tap / strum), toggleable on the spot with `T`. The whammy
meter highlights bar pressure; `P` or its chip starts/stops a quiet test tone
(440 Hz at rest, approximately 330 Hz fully pressed). Music volume and
the browsing mute badge apply.

Settings have seven categories plus **ALL** and **CHANGED**, a fixed-height
list and a detail panel. **Ctrl/Cmd+F** or `/` searches names and descriptions;
**Tab/Shift+Tab** switches categories. **MISS FEEDBACK** groups tone, volume
and replay alongside effect, colour and intensity, with sound and visual
previews. Setting either miss volume or visual intensity to 0% disables it.

**TAP MODE (NO STRUM) defaults to OFF** (SETTINGS > PLAY & INPUT): strum
notes require both frets and a strum. Tap assistance remains an explicit option.

Settings (volumes, scroll speed, effect toggles, accessibility,
fullscreen), the latency calibration and the video offset live in-game
and persist between sessions. **FLASH SYNC** decides what the stage's
white flashes follow: `ROOM LEVEL` measures the room through your
microphone and fires over a threshold that sets itself, `SONG BEAT`
puts every flash on the song's own beat and needs no microphone at
all. Existing charts in `songs/` appear in the song browser.

## Chart Format & Song Importing

BeatByte uses a versioned JSON chart format documented in
[`docs/chart-format/`](docs/chart-format/). Songs are imported from common
audio formats and analyzed automatically:

```text
song.mp3 → analyze → generate → preview → play
```

Automatic charts are meant to be **playable, not perfect** — the toolchain is
designed for a `generated chart → human correction → final chart` workflow.
**[docs/importing-songs.md](docs/importing-songs.md)** walks through the whole
flow (every command in it verified end-to-end); see
[`docs/audio/`](docs/audio/) for analysis quality notes.
The [local audio-to-chart pipeline](docs/audio/song-chart-prototype.md)
is required for new audio imports, with stage progress and four difficulties.
Legacy generators and finished-chart imports are disabled; their source remains
available for historical research. A missing installation is an import error.
The pipeline also provides scripts and benchmark findings.

### Existing community charts

Existing Bridge, community and game-rip songs remain playable. New imports
from those chart packages, including the Bridge bulk downloader, are disabled
since 0.19.3. Add an audio file through the installed song-chart pipeline instead.
The archived format and import design are documented in
[docs/bridge-bulk-import.md](docs/bridge-bulk-import.md).

## CLI

The tooling binary is `beatbyte-cli` (the game itself owns the `beatbyte`
name):

```bash
beatbyte-cli analyze song.ogg      # BPM, beats, onsets
beatbyte-cli validate chart.json   # validate a chart file
beatbyte-cli inspect chart.json    # summarize a chart
beatbyte-cli awards --locked       # one player's achievements, earned and not
beatbyte-cli demo                  # render the synthesized reference tracks
beatbyte-cli review chart.json     # what the recorded sessions say about a chart
beatbyte-cli context --all songs/  # what the analysis says at each note
beatbyte-cli telemetry status      # what is in the gameplay store
beatbyte-cli sync --hub raspi5:beatbyte-hub  # one career on several devices (no song files travel)
```

Legacy `generate`, `study`, `classic`, `redesign` and `bridge` commands refuse
without writing. For audio authoring use `tools/song-chart/bbchart.sh generate`.

`beatbyte-cli telemetry` also has `import`, `list`, `show`, `export`,
`problems`, `generators`, `calibration`, `input`, `music` and `bench`
— all of them reads of your own machine's store. See
[the workflow notes](docs/development/workflow.md#reading-the-telemetry-store).

## Testing

```bash
cargo test --workspace          # 2390 tests
```

| Crate | Tests | Covers |
|---|---:|---|
| `beatbyte-core` | 243 | The achievements (three hundred entries with unique ids and titles, every category and tier used, secrets kept to a sane share, the autopilot earning nothing at all, a first run earning the first steps and nothing that needs a career, an achievement dated to the run that earned it rather than to the sweep, a missing signal never granting anything, an unlock never taken back, progress reported for the road as well as the arrival, a day streak counting days rather than runs even when one day holds two, the calendar reading the day the export stamps, Valentine needing both the day and a love song, a sitting broken by a long gap, redemption needing the defeat to come first, improvement measured against your own earlier best on the same song, an assist unable to buy the hardest ones, a co-player earning their own, every rule variant reachable from the catalogue, every test variant used by some achievement, and no two achievements asking for exactly the same thing), the roster (one name per person whatever the casing, ids that climb and are never reused, a hand-edited file that cannot make two players share one, the adoption firing once and only for the first player), the statistics (the autopilot counted in no aggregate however the filter is set, a co-player having played too, a missing number lowering no average, volume counting every run where quality counts only the finished ones, overstrums per minute rather than per run, a trend needing more than two points, a duel needing the same song at the same difficulty and taking each side's best, every difficulty appearing played or not, runs sorted oldest first whatever order the log is in, and days counted the way the export stamps them), the play-history schema, timing windows to their exact boundaries, judgment, scoring, combos, HOPO and tap rules, the strum grace a classic chart carries (a fret that follows its strum within the grace hitting the note judged where the pick landed, a late one leaving the overstrum charged when the grace ends, a late strum holding the note it waits for so the late half of a window is not missed first, two strums before the fret making the first the extra one, a chord waiting for its last fret, a lifted wrong fret counting as the correction, a strum answered on a hammer-on being ONE hit that forgives no second strum, a rewind dropping it, and a chart without the rule playing exactly as before), the hype meter and which phrase a note belongs to, the rock meter and its single fail transition, the telemetry schema, the vocal chart (concert pitch as the anchor with an octave a halving, silence reading as no note rather than as a very flat one, a semitone being a hundred cents and the sign saying which way, octave-independent comparison forgiving the octave where strict counts every cent of it, the fold defined at the tritone, a bend interpolating between its points and holding at its ends rather than running off, an unpitched note never offering a target, lookup finding the sounding note and nothing in a rest, and validation catching an overlapping phrase, a note outside its phrase, a pitched note with no pitch, an unpitched one carrying one, a pitch no human produces and a token range pointing at tokens that do not exist), and the judgment of a singer (a run in tune scoring everything and a silent one nothing, the cent bands landing exactly where the config says with a harder difficulty asking for better tuning and nothing else, an octave forgiven by default and counted in strict mode, LOUDNESS NEVER A REWARD — the same performance at a whisper and a shout scoring identically — a frame the detector is unsure of not voting, coming in late costing timing but not the note, letting go early costing the hold so a perfectly tuned note held two fifths of the way is not a Perfect, a wobble costing steadiness while keeping its average, RAP judged on delivery with no pitch error and no stability to report, a bend followed rather than averaged, the streak's multiplier ladder and the phrase that resets it, a clock snapping backwards and replaying a quarter second not being paid for it twice, a dropout not counting as held time, a clipped frame holding the note without tuning it, and the range reported being the one the singer reached rather than the one the chart asked for, and a run summing itself up without counting what nobody sang — an all-rap part not penalised for having no pitch, and an empty run having no score at all rather than a bad one), the words meeting the notes (a word landing on the note it is sung on, a word HELD across several notes on all of them and a note spanning two words carrying both, a word straddling a phrase boundary going where most of it is rather than into both, a word sung where no phrase was found dropped rather than put on notes it is not on, a rest left unlettered, and a second linking pass not doubling anything) |
| `beatbyte-chart` | 297 | Format validation, untrusted-input limits, the audio-timeline marker and the one-time move onto it, chart generation, difficulty derivation, musical quantisation, chart versions, energy-aware escalation, jack-free lane flow, burst discipline, accent chords, LRC/enhanced-LRC lyrics parsing, the `words.json` reader under the same caps (character spans, real line ends, all-estimated lines shown line-timed, instrumental markers dropped as gaps, the alignment winning over the `.lrc`) and the per-song lyric offset sidecar, and a repeated section charted as a copy of its first occurrence on every difficulty (the metric seeing the difference without the copy, copies on the grid, an impossible repeat skipped), and the difficulty redesign moved here from the command line so the game runs the same one (hard and expert regenerated while easy and medium are carried note for note, a fresh generation compared through a reader's eyes so an unchanged song writes nothing, a different metrical level refused where two readings of the same grid are accepted), and the vocal sidecar (a fresh file round-tripping with its absent fields absent, the lead found by role rather than by position, staleness decided from the schema, the pipeline version and the audio's hash without re-analysing anything, the files that would mislead refused, and a half-written `.part` never loaded while an oversized one is refused rather than read, and only WORD-timed lyrics becoming tokens — a line-timed file cannot say which note carries which word), and the musical context sidecar (a strong downbeat saying all three things, a note the generator placed from the grid admitting there was no onset under it, an offbeat landing between the sixteenths, a song without a grid refusing to guess a bar position, the sidecar indexing MERGED chord events rather than chart notes, a chart that has moved on getting nothing back, and a NaN in the analysis becoming a zero rather than a panic); and the two rules every catalogue lookup shares — whether an entry is the same recording by length (the larger of an absolute and a relative allowance, because one threshold either lets a remix through or turns away the rip) and what to even ask for (a download's furniture off the query, a real subtitle left on, since `Two of Hearts - Skatebård Remix` is a different recording) — here rather than beside one caller because there are three; the twin contract every KIND of twin shares — a twin known by its FOLDER and not its title (a player renames songs, and one of these had been), a twin of a twin naming the chart it was made from rather than the mix (one prefix comes off, not all of them), a prefix added once, a chart's analysis sidecar counting as the CHART's file rather than the song's so it is never copied into a folder whose chart it does not describe, a half-written twin not counting as finished, a subfolder skipped rather than fatal and a failed copy failing the run; and the classic twin (the active chart by the classic rules with the ORIGINAL untouched byte for byte, a chart that would not change getting no twin at all rather than a second browser entry playing the same notes, a finished twin left alone, the study kept in the name of a twin of a study, and a recipe that names what it carries), and the classic programme — the strum grace a chart carries (validated against the engine's bound, reaching the track, an empty rule set leaving the hash alone), the ladder (only ever taking away, a sixteenth run thinning to eighths, the crowded before the lone and a fret change before a repeat, neighbours re-scored so a run loses one note rather than all, the first note kept, chords and sustains protected, Hard's pairs never green with orange, Medium drawn in to two frets and folded to four passage by passage, a hammer-on never across a gap the thinning opened, each ladder ingredient touching its own level only, and the flags read AFTER it), and chords only from heard polyphony (a power chord two classes a fifth apart, an octave one note, a weak overtone not a string, what starts near the moment only, every one of the 480 lane × interval × class × level shapes one the level can hold, a chord run on eighths where the level allows it, the share and the triples ceilings strongest first, an existing chord its author's, and no chord guessed without evidence); the polyphony sidecar refusing anything insane, and the analysis sidecar carried by moment; and the in-place upgrade of an import — written into the song's own folder as the next revision and made the one that plays, the first chart untouched, the song's title kept without a tag, no twin folder, a second run writing nothing — and a hand-edited chart never upgraded, nothing even read to find that out, and levels a download only copied from the one above (or left as a stub of a few notes) found and derived like missing ones, a copy judged against the nearest level above, a sparse song not mistaken for a stub |
| `beatbyte-game` | 1026 | The achievements store and screen (a sweep announcing each unlock exactly once so finishing a song never re-shows the same banner, two players keeping separate stores, a store round-tripping and a file from a later catalogue reading without its unknown id being findable, the store sitting beside the other save files; a secret giving up neither its name, its description nor its progress bar until it is earned and telling the whole story once it is, a visible achievement showing how far along it is, the store rather than the current rule deciding what is earned, the filter and the category narrowing the list, the CLOSEST sort answering what next with the finished ones out of the way, the NEWEST sort dating only what has a date, the category cursor stopping at its ends like every other list, the footer naming the state of every cycle, the tier filter narrowing the list, category tabs carrying how many are earned, the screen built for real keeping its secrets in the `Text` nodes it actually spawns while a plain achievement stays uncovered, play changing what is drawn, and the first-run path telling an empty roster where to go rather than listing a hundred locked achievements under nobody's name, and every line of every row refusing to wrap so the scroll arithmetic's one-measured-row assumption holds, the category, filter and sort each rebuilding the list while a cursor move does not, a visit through the roster not sticking to the screen, and Escape going back where the screen was opened from), the song search queuing the background work its settings ask for (no twin any more; a vocal chart when that setting is on) and queuing nothing for what it did not find, and a player's import getting no study twin but its chart improved in place — never a Bridge chart, a game rip or an old twin, and under the autopilot only when its switch asks — while only the harness's own switch still asks for a twin, the editor's two questions (leaving offering SAVE first, a generated revision offering no overwrite and saying why, a new revision preselected until the session has saved and then the revision it made, a file outside the scheme only overwritable, the cursor stopping at both ends, Esc cancelling and a letter picking only an answer on offer, every answer its own letter, the HUD naming the revision and who made it), the delete rule (the key that asks never answers however often it is repeated, only `Y` answers, anything else takes the question away, a `Y` pressed in the same frame as ENTER does not also start the song, and the answer key triggers nothing else on that screen), the roster screen's typing rule (a printable key is TEXT while the name field is open, so "S" types an S rather than opening statistics; control characters never entering a name; the footer offering only what exists right now; a player's line counting in the right plural and dating its last run to the day), the one-time adoption of runs older than the roster (human runs claimed, autopilot runs never, somebody else's left alone, a damaged line copied through rather than dropped, and claiming twice changing nothing the second time), the statistics screen (its six views cycling both ways and stopping at the ends, the two that were merged away being gone from the harness as well as from the screen so a shot cannot name a tab that no longer exists, A FINDING NEVER RESTATING THE TREND the chart below it states per difficulty (pooled, it read 5.7 four lines above 10.6), each stating the question it answers, a trend said per ten runs or not at all, a drift reading as a side on the results screen's own thresholds, a played time in minutes until it is hours, and — over a store holding two players, four difficulties, five ages and a practice run — THE FILTERS MEANING THE SAME THING TO THE PLAY HISTORY AND TO THE TELEMETRY STORE across the whole sixteen-way matrix, which they did not before: the chips were drawn over every tab while the snapshot took no filters at all, so on half of them pressing one rebuilt the screen and produced a byte-identical answer; and the screen SAYING HOW MANY RUNS NAME NOBODY rather than dropping them in silence — the count obeying the window and the difficulty it is stated under, staying at zero when no player is asked for because nothing is then left out, and counting in the right plural), the plot kit (a flat series still having a range to draw in, a value outside the range drawn on the frame rather than past it, bounds widened to a rule and clamped to what is possible, ticks landing on numbers a reader expects, a segment placed by its middle and leaning the right way, a repeated point leaving no zero-length node, and axis labels reading as the quantity they measure, and EVERY LABEL GIVEN A FIXED COLUMN SAYING IT DOES NOT WRAP — a text node with an explicit width is measured against no space at all and breaks at every blank, so "OFF THE BEAT" stood three lines tall in a 96 px column and, unchanged, in a 160 px one), the menu sound (every sample played at one shared level under the old beep, the choice voicing only a cursor move and a value step while confirm, back, refusal and toggles keep their voices, MENU VOLUME scaling every menu sound and 0% silencing them), loudness matching in play (the song gain from the sidecar only while the setting is on, unity without one, the browser marker naming the worst issue, the AUDIO column's word and its sort with the poor files first, the import warning), the Hype step's flash and pop (full at the credit, gone after their windows, restarted rather than stacked, off under reduced flashing but for a halved swell, and only a COMPLETED phrase counting as a step), UI kit contracts, list cursors stopping at their ends rather than wrapping, a scroll panel without a mouse-wheel reader refused, a chosen chip differing from an unchosen one in fill AND border AND text with hover answering on the unchosen one (the statistics tabs were bare words whose only cue was colour), a device footer saying something on the frame it is born (spawned empty it is MISSING for a frame, which is the frame a screen that rebuilds on a background job actually shows), settings persistence, the input tables and binding labels, the color language, library scanning, import naming, the X-plorer report decoder, texture geometry (and the stage deck's own: black 2 × 1 m panels in a seamless tile, a panel rim eased rather than sawn with a joint that is dark but not a hole, paint black enough to leave the colour to the light, gaffer tape sparse and off the joints, the joints never polished; and the neck's borders: every theme's motif drawn with real edges, round in metres rather than stretched by the tile, repeating without a seam, mipped and in relief, and a contact shadow that starts at the neck's edge, faces up on both sides and holds its dark long enough to be seen when blended in linear light), the song ribbon, list scrolling, the instrument neck's gates and colours, hit-label placement, the rock meter's zones and fail arming (and its dial: the band brightening the way the needle turns with a soft flank on every tick, three zone bands cut exactly where the meter's zones change and tiling the ring, the band under the needle lit and the rest dark, and only the red one breathing while the crowd turns), the band's beat-driven poses and placement, the hit flame's ignition, flicker and embers and its character (no two frets' flames alike, the same fret's the same twice, every trait inside its bounds, a stretched flame narrower and a sagging one fatter, the core whitest at the strike and a dying mantle reddening, some snuffing and some lingering but all out in time), the Star-Power arc's crackle, the settings rows' alphabetical order, the debug overlay's table, frame-rate colour and key, the search closing on Esc or its button with the filter kept (q a plain letter again), fuzzy scorer and ranking, the scoreboard's structured key and migration, gamepad hot-plug policy, the star-note rule and its live rim swap, the browser preview's rest-and-hush policy, Room Stage's event mapping and its drop-never-block queue, which music the clock may follow and that a fresh timeline follows none until its song is anchored, the autopilot's teleport rule, the 3D sparks' flight, the Hype tube's easing, breathing and climbing band, its star crown's poses and the sparks in its charge, the blind taste test's decisions (the pair a song folder offers, a window cropped so each side runs out rather than being stopped, both sides getting the same run-up, and the verdict naming the version the session log names rather than the slot it played in), the background song work (the vocal chart needing its own setting AND its own harness switch, a queued song carrying exactly what was asked for and an empty job never queued at all, and a scratch name that cannot escape its parent), the vocal ribbon (the playhead standing where the lookahead puts it, a higher pitch drawn higher, only what is in the window drawn, the range following the whole visible window rather than the current phrase so a high phrase is already in it before it arrives, one note not drawn at infinite magnification, the range easing rather than jumping and a dropped frame not teleporting it, THE ARROW POINTING THE WAY THE SINGER HAS TO MOVE — sharp means sing lower, which is the single most confusing thing this HUD could get backwards — the colour saying how far off without reading a number and reading the same sharp or flat, a bar covering the time its note covers and clipped rather than moved at the edge, a note out of the drawn range pinned to the edge rather than dropped because it is still something to reach for, rap not drawn as a pitch to hit, and the readout's words — LISTENING, NO VOCAL, TOO LOUD for clipping, the cents with their sign, and a plain frequency where there is no target to be wrong against), the microphone opening for the stage OR for a song that has something to sing and otherwise staying shut, the mute badge (its speaker drawn from cells that must cover WHOLE pixels — at a cell and a half the cone's one-cell steps blur into one another and the icon reads as three bars — every cell inside the box it reserves, the two states sharing the speaker so the eye reads the change, and muted drawing the speaker and NOTHING else because eleven cells is not room for a second mark; one answer per situation with a toggle leaving the other two alone, every screen belonging to exactly one situation and the autopilot winning wherever it is, a settings file from before this keeping the sound it had, an env var silencing one test run WITHOUT reaching the file, the word that names what just changed getting out of the way again, and the one-push-per-change rule now counting the SITUATION too so the browser's silence cannot walk into the song), an empty library told apart from an empty search, the chart-timeline migration (moved, marked, or left alone), the karaoke display's rules (glyph windows from character spans or an even split, the real line end and the lead-in that waits for it, the gap countdown on the beat, the pulses above the band, the colour step on the word being sung, a line-timed line standing unlit through its lead-in, the pause menu's per-song lyric offset), the catalogue lookup's three steps (a length rule that takes the larger of an absolute and a relative allowance, a download's furniture coming off the query while a real subtitle stays, the search picking the closest entry the rule accepts), what a song still owes (an untouched instrumental owes a chart and not an alignment, the two marks saying what IS rather than what is missing and staying two independent facts, every chart mark fitting its column and a redesign never drawing like a first draft, the sorts putting the work first, the scan reading both facts off the folder) and that a catalogue entry of another length is another edit, the rule that a printable key is TEXT while a field is taking keys (a typed space used to start a song, in the filter as well as the new field) and that Enter still plays from the filter but searches in the field, a found song being filed under its own name rather than the video's id or the raw query (a published title losing its furniture, the channel standing in for a missing artist, a typed artist still winning, and nothing that could build a path surviving into a file name), the song search (the ADD-A-SONG field taking every letter including the one that opens it, Esc cancelling it and forgetting what was typed, a closed field ignoring keys, an empty one never reaching the network; an id that is not a plain token never reaching a URL, A LINK IN ANY SHAPE NAMING ITS VIDEO (watch, youtu.be, shorts, embed, music, the bare id, and through whatever the share button appends) while anything not certainly a link stays a search — because a wrong answer there downloads some other video — and a paste arriving as one line whatever the clipboard held, A FETCHED SONG RECORDING WHERE IT CAME FROM — the video id read back through the store and found in the FILE, since a field that only lives in memory answers nothing on the next launch, while a dropped file stays a local file with nothing to name, a recording of the wrong length thrown out on the catalogue's own rule, a title that admits to being live or karaoke ranked below one that does not, ties keeping the search engine's order, the CLI preferred over a stored key and OFF meaning off, an answer that names no candidate changing nothing, and a recording judged on the instruments rather than on its name), the primary mouse button strumming for the keyboard player and never for a pad, the song ribbon naming the song rather than its folder's version tag and the difficulty as a tag after the song and leaving it out rather than guessing before a track exists, its progress bar running clear of the title's deepest ink, the hit line ending inside the neck rather than hanging off it and lit without glaring, the light rig hanging inside the picture at every window shape, the deck reaching past its bottom corners, the side fills that light the floor outboard of it, the hall being wider than the picture with a truss that crosses it, and the heads spread evenly to its ends in matched pairs, the PA clearing the neck's sightline while standing at the stage's edges with its faces turned toward the player, the strips swinging with the toed-in stacks and running the deck's own edges, a redesign needing a folder where a built-in has none, the chore runner (its bar creeping toward the end without arriving, a finished job lingering then going, one job at a time with the second told why) and the panel it shares with the import and the search (an import first, a chore never pushing a running search off it), and the fog machines (a noise-cloud sprite that never shows its square and is not a disc, a fade that steps down a shared material ladder in steps too small to see, fog that is white tinted by its side's wash, the per-frame fog systems holding no material store at all, a low fog lying on the floor outboard of the PA that drifts and is the same every time, nozzles outboard and blowing further out so nothing drifts over the highway, a puff never seen to appear or blink out, its path wandering rather than straight with no two curling together, firings irregular but deterministic and the two machines out of step), the debug overlay's difficulty row fitting its plate where a fourth cell on the score row would not, songs asked for while one runs lining up (the same one twice asked once, a full line of five refusing) and the status row saying whether a song started, waits or is already on its way, a search that matches nothing offering the typed name online, a community chart named in the status line the way its chip is named, no catalogue lookup without an artist, and — ignored by default, network and ffmpeg — *Kryptonite* brought in from the real catalogue as COMMUNITY 1 into a throwaway folder and found "already in your library" the second time, the search running wherever the player is (its poll on an app that has no screens at all) and the overlay it draws on (an import outranking a background search and the search taking the panel back once the import's moment passes; the phases running forward and ending at the top, a dwelling phase creeping toward the next mark without ever arriving, a retry never walking the bar backwards, and a finished search lingering for a moment rather than for ever), the smart-lyrics rules (every reason an alignment cannot start as a readable line, a model still being checked told apart from a missing one, the LYRICS MODEL row's values and subtitles fitting their columns, a build without `ml` saying so); the stage's surfaces (normal maps that lean away from a hill and tile seamlessly, data tiles never sRGB, mip chains down to one texel), the PA (stacks seated on the deck, cabinets without a gap, the head below the camera, cones that stroke on the beat), the figure builder (soles on the ground, planted feet through a squash, raise forward and spread outward, the drummer seated), the card crowd behind it (every card on the deck behind the dancers and clear of the PA, the same crowd every run, every Hype pose used, at most a dozen phones and only in a raised right hand, every card turned to the camera, a bob that is still at zero energy and only ever lifts, every atlas cell holding one person clear of its border, raised arms reaching above the head, and a top edge catching the rim light — which is what showed the short haircuts had been drawn smaller than the skull), the shirts dressing an audience rather than the walls, the backline behind the band (every amp on the riser, behind the players and clear of the drum riser, seated piece on piece, as tall as a player, no two pieces overlapping), the guitar body (one star-shaped outline with two horns of unequal length, a cutaway between them and a lower bout wider than the upper, and every face of the extruded body — the side wall too — pointing the way its normal says), the crowd (every move still at zero energy and inside the limits, arms up under Hype, the jump on the downbeat, no dancer in the bed or on the riser or reaching into the bed, the same crowd every run, STAGE MOTION off writing nothing), the rig (the lamp and its mantle wearing one cone, every lamp on the pivot that swings its mantle), the shadow roles (every ghost marked), the deck's lacquer being broad enough not to mirror a point light into the boards and the back-corner fills grazing the deck from outside the room, the PA monitors (the 5×7 dot font, the level shown as dBFS + 100, the panel standing on the head as wide as the head, and the contract that a silent device shows no monitor while a measurement shows both) and the light show (the self-setting threshold landing at its duty target, climbing twice as fast as it falls, learning nothing from silence and staying off the noise floor; the punch on the rising edge only; the ceiling strobe's shuffle hitting every lamp once a cycle with a dark gap between hits, off under reduced flashing, and one lamp flaring white while its neighbour and the key light do not; the strips on the riser edge, the rails and the stacks; a comet's eased throw, tail and bow, a spark cluster dying by dimming, the hashed schedule; and FLASH SYNC's second clock — the setting choosing between them, every flash landing on a beat with every burst on a bar line, a burst start rounding up where a flash inside one rounds to the nearest, a new song putting the schedule back where a clock correcting itself by a fraction of a beat does not, the ceiling flashing on the song alone in a room with no microphone in it, and a clock name this build does not know costing that setting and nothing else in the file), and the star-power impulse (only a WHOLE phrase lighting anything — not a single star note on the way through one and not a phrase with a miss in it — the player who earned it getting their own neck while the ceiling and the screen belong to the room, the three shapes reading as one impulse and all of them zero before it starts and past its end, the edges carrying the flash while the board takes a floor in BOTH the glow and the whitening because the one is computed from the other, a neck that never reaches white, a landing note still louder than the glow it lands in, the flat view's guide strips running from their own dim rest to their own lane colour and coming back down rather than merely ceasing to rise, reduced flashing removing the screen flash entirely rather than dimming it, the brighter of two flashes winning so the screen never jumps down and one quad meaning the alpha cannot accumulate, a pause mid-impulse not freezing a white screen over the menu, entering gameplay starting clean, judgment untouched by any of it, and the impulse's own report naming the moment it fired, the peaks that were really applied and the values left behind), and that a record is the SONG's rather than the name's — one keyed by song id survives a corrected title, one set before the song had an id still counts and MOVES the first time it is played after (two records for one song would diverge), and a version-2 file, which is every file on every existing machine, reads as records keyed by name; and the two ways a song row is built — a document newer than its chart being what the row shows, a chart written after its document (an editor save, a redesign, a hand edit) sending the row back to the chart, and both paths counting a chord as the ONE note it is to hit rather than as its rows, which is the number the difficulty rating is computed from; and that an imported song carries its document from the first play — without one it has no id, so its records and its recorded sessions would be keyed by its name — a re-import keeping that id and the moment the song arrived while following the chart version that now plays, and the document it writes really being one the browser will read rather than merely a file; and the quiet pass that fills what a document lacks — standing aside while the player plays, while they are waiting for something they asked for, and for the first seconds of a session, and queueing only songs that still owe a fingerprint while leaving a folder with no document alone, because writing one is the import's job; and the document screen, which shows nothing rather than an empty panel for a folder that has none, and reads a study twin's header as the song it practises; and a CHAIN of twins in the browser — a classic twin of a study following the study it was made from, the family standing together under the original whatever the sort, and nobody dropped or listed twice, which the old rule (an original may not itself be a twin) would have done to the chain's last link; and the browser's SHOW filter — a version's origin read off its folder (a Bridge folder a community chart, a game-rip folder a rip, everything else an import), the filter cycling through all four and admitting only its own, and, through the real system, a family narrowed to its matching versions and gone when none match; version chips named in words with no GS, CL, BG or GR tag anywhere; and the MC queue knowing a song by its folder whichever revision plays, finding each queued song where it is after a rescan and reporting a deleted one instead of playing its neighbour; the controls screen (the Escape that cancels a key capture not also leaving the screen, a captured key bound without moving the cursor); the browser's action menu (its groups in one order with each group's tools together, PLAY first and DELETE alone at the end, a downloaded chart never offered a redesign, SWITCH REVISION offered only when a folder holds more than one revision, a chord naming the machine's modifier, the ALL KEYS page listing every shortcut because it is generated from the same table, and a pad's green fret or either Enter playing from the search while Space stays text; the delete dialog deleting only on purpose — KEEP preselected, only the DELETE row or `Y` deleting, Back keeping, no input leaving the question standing; the statistics going back to the roster unless the main menu opened them); and the six list screens' systems initializing together without a query conflict, which no single-system test can see and which once stopped the game at launch — the song browser among them; and the browser's NOTE PREVIEW (no chart read until the cursor has rested a second on the song the audio preview plays, so arrowing through the list never asks for one; the audio preview's rest counting on after its song starts, because that is the clock the notes wait on; the notes in view exactly those between a quarter second behind the strike line and two seconds ahead, a held note staying until its tail has passed; a chord counting once in the density and one burst not passing for the song's pace; the clock waiting for the seek to the hook instead of anchoring on the file's start; the last eight charts kept and an unreadable one remembered; the box showing after the rest and gone the frame the cursor moves; another difficulty redrawn without reading the chart again; the curve lit up to where the song stands; and an idle or unchanged frame writing no node of the pool); and the roster's HAND (LEFT or RIGHT on a row choosing that hand while Enter only chooses who plays, `H` and the chip turning it over, a left-handed row drawing orange first and a flip sliding from the old order, one lane formula for the whole highway so a mirror reaches every part of it, a mirrored keyboard playing the other end of the neck while a guitar's green stays green, and a left-handed guitarist fretting with the other arm on a turned-over guitar that still faces outward); and the stage's RENDER SCALE (a fast machine never leaving full scale, missed frames stepping down one settled step at a time and never below the last, a single hitch or frames that say nothing about the stage not counted, a long calm probing one step sharper and a failed probe not tried again, the scaled size never vanishing, only a stage drawn straight into the window sharing its frame with the 2D camera, the bar lines sharing one material per fade level, and a material written only when its colours really change, a step to another scale getting a FRESH image because resizing a render target in place quits the app, and GPU mesh preprocessing on everywhere unless a probe or an explicit "off" turns it off for a measurement, while the stage camera draws directly — without GPU culling and indirect draws — on Intel Macs only, a probe and an explicit override winning over the platform; and the LIGHTER VENUE — no fog machine, no haze, one LED-wall row and only the crowd's front row — on Intel Macs alone, Apple silicon keeping the full room and `BEATBYTE_LITE_VENUE` overriding either way; and the GRAPHICS choice — only FULL leaving performance mode, AUTO adding smooth edges on a machine measured to get them free and on no other, a settings file from before the choice reading as AUTO unless it had switched performance mode off, the derived switch following the choice through a load and a save, and the frame report calling a frame long only against the last window's median) |
| `beatbyte-audio` | 244 | The loudness meter on the standard's calibration signals (−20.0 / −23.0 LUFS at 48 and 44.1 kHz, the K-weighting's shelf and high-pass, both gates, true peak between the samples, the loudness range), the gain law (target unless the peaks forbid it, nothing measured = nothing changed), the sidecar round trip and the quality checks (a lossy low-pass found where it is and a full band not, clipping as flat tops rather than loudness, the verdict at every threshold, lossy by container), the channel-keeping decode's song gain riding on the volume, onset detection, tempo estimation, melody contours, the structure stage (an A-B-A-C song's planted chorus found at the right beats and nothing else, silence appended to it matching nothing, the run growth, bar snapping, bar indices and the non-overlapping pick), the song clock and its practice rate, the speed position map, the error-sound voices, real-file decoding for every advertised format, the container's declared encoder priming and that both decode paths skip it sample-exactly, the resampler's length, passband, stopband and determinism, beat tracking and the kick channel, the analysis-evaluation metrics (MIREX beat scores, Rekordbox XML and ANLZ grid import, corpus pairing, synthetic corpus), the mute gate no volume write can lift, the microphone path (a device rate picking a decimation that never lands under the target, a stream decimated in one call and in a hundred awkward blocks coming out identical, a factor of one being a true pass-through, the pitch surviving 48 kHz to 16, an aliased tone filtered away WITH the gegenprobe that an unfiltered fold really would read as a confident A4, frames a hop apart stamped at their window centres, the known latency being half a window and nothing else, a silent stream still producing frames that say so, a ring that does not grow with the song, and the three subtractions that put a captured frame on the song's timeline, the round-trip calibration (a chirp found within a millisecond of where it was placed at four different delays through noise, a room that heard nothing saying so rather than handing back its loudest accident, and the chirp itself being a sweep that starts and ends quietly), and the anchor's reconciliation — a fifteen-second jump snapping in one step where a hundred parts per million of crystal drift is eased out over two hundred frames without ever snapping), the vocal tap on that one stream (off until something asks, each frame drained exactly once, and a game that stops collecting losing the OLDEST singing rather than the newest), the vocal pitch detector (McLeod's NSDF: a sine read to a few cents across four octaves, a detuned tone reported detuned rather than snapped, a vowel whose second harmonic is louder than its fundamental NOT read an octave high, vibrato followed rather than smoothed away, silence and a quiet room and noise all refused a pitch, two voices at once never committed to one of them, a clipped window marked while its pitch stands, a window too short for the range saying so, an impossible configuration clamped rather than fatal — and, in its own test binary behind a thread-local counting allocator that is proved to count and proved not to count another thread's, zero heap allocations per hop across 600 of them), the separator service (the four-stem invocation, the two-stem one the Guitar Study twin keeps, the output layout, a run that exits successfully with a stem missing, and a missing tool as a named error that tells the player how to fix it), the stems themselves (a singer told from separator bleed, three seconds of singing in a minute still counting, the backing as the sum of the other sources — truncated to the shortest, refused when they disagree about format, clamped rather than wrapped — and the audio hash against the published empty digest), and the segmentation (a lone octave jump removed while vibrato passes through, the median never voting across a rest, a consonant bridged where a rest is not, a gap at either end having nothing to bridge to, a held move splitting where a scoop and a three-second drift do not, a flat note keeping no contour while a bend keeps its corner, a melody coming back as the notes it was built from at the time it was sung rather than half a window early, a long silence starting a new phrase, a blip and an unconvincing run refused with the gegenprobe that a good one is not, silence and noise yielding nothing, and the same stem analysing to the same chart twice), the stem manifest (a settled answer never paid for twice so an instrumental song is not separated again on every start, the questions still worth asking asked — never tried, the separator arrived since last time, a transient failure, audio that changed, stems the player deleted — the state riding along in the JSON, and a manifest unable to point out of its own directory), the karaoke track (the default level needing no mixing at all — proved by the one thing that CAN tell the early return from the full pass, that asking for no original singer succeeds even against a stem the mixer could not have used — the singer returning at the level asked for and clamped rather than wrapped, the level living in the file's NAME so moving the slider cannot replay the old mix, and a built mix reused rather than rebuilt, proved with a marker because a rebuild writes the same bytes), a song longer than the decode limit refused as a SETTLED failure rather than half separated; and reading what a file says about itself in ONE pass — a full set of Vorbis comments coming back whole (a track number written "3/12" giving 3, a comment travelling as DESCRIPTION because that is what ffmpeg writes), a key nothing maps sitting AHEAD of every wanted tag so a reader that stopped at the first unknown one would fail rather than quietly return less, and a file with nothing to say saying nothing at all rather than "Unknown"; and the song-level measurement — band shares that account for the whole spectrum, a bass tone and a bright one landing in their own, A440 reading as pitch class 9 (off by one here and every key is off by a semitone), a steady pulse coming out both denser and more periodic than a held note, a song loud throughout out-scoring one that is half silence, a song too short to window measuring NOTHING rather than zero, a chroma shaped like a key being read as that key for all twenty-four, silence having no key at all, a relative major and minor reading as the thin difference they are — and, as the counter-check for all of it, WHITE NOISE producing a flat chroma and no key, because a measurement that reports something is believable only once it has been shown to report nothing when there is nothing |
| `beatbyte-cli` | 58 | The play-history export (CSV quoting, UTC stamps, report filters), review analytics, the design dossier and the redesign rollout: section windowing, evidence thresholds, hash binding, the mastery veto, write instructions, carried difficulties, and the currency check comparing what a reader would get rather than what the generator produced, and the vocal command's scratch naming and its status line (a settled answer never reported as queued, a manifest for other audio reported stale) , and the library migration's two rules: a first document is a creation rather than an update (asking afterwards made every creation report itself as an update), and a sidecar is never mistaken for a chart while a hand-named one still is; the sync end to end — two devices and a hub in a scratch directory, rsync and all: one career after two syncs each way (one person under two ids, every run once, the best score and the earliest achievement, the newer shared setting while calibration and the API key stay, telemetry rows once, both versions of a chart made twice), the API key nowhere on the hub, a deletion travelling instead of being undone, a blob that does not verify refused with nothing written and the lock released, a dry run touching nothing, a held lock respected and a stale one broken, the settings read where the game keeps them; and the screenshot comparison — the same picture is the same, a rounding wobble within the channel tolerance is not a change while one step past it is, the box of the changed pixels holds every one of them, a buffer of the wrong size is refused, and folders pair by name, and `relevel` writing a new chart version over copied levels once — the parent untouched, a second run silent, a song too sparse to thin left alone |
| `beatbyte-editor` | 85 | Every edit operation round-trips through its own inverse, phrases and difficulties included; an edit on one difficulty leaves every other one exactly as it was; bar:beat:tick and time convert both ways over a whole grid, follow a tempo change and extend past the grid's ends; a save names its target — a new revision takes the next number, is made active, marked as hand-made and bound to the revision it came from (a second one descends from the first), an overwrite rewrites the revision being edited and keeps its parent, a generated revision is never overwritten and a file outside the scheme is never split into revisions — writes nothing when nothing plays differently and nothing when the chart does not validate; the pointer hits what is drawn (head, length tab, empty lane, ruler; the nearest of two heads), a zoom keeps the time under the pointer in place, a box selects in either direction, a group moves onto its own old spots as one undo step while a note outside it still refuses the move, a length drag never goes negative, and the waveform envelope finds a peak at every zoom; the playback speeds cycle, a loop region orders its ends and refuses a zero length, and the playhead wraps at its end; undo and redo stay on the difficulty being edited (a new edit keeps the others' redo, a step never mixes difficulties, a missing difficulty is added empty as an undoable step); a paste keeps rhythm, lanes, lengths and HOPO and is refused whole onto an existing note; a phrase replaces the ones it overlaps and joins a neighbour with no note between them (both ways, in a chain, a note on a phrase edge not counting as in the gap) while a note in the gap keeps two apart; the inspector takes seconds or bar:beat:tick and says what is wrong with a bad value; the warnings find a note under a held tail (a chord is fine), stacked notes, senseless lengths, notes before the song or after the music, and the next one wraps round; a playtest plays the loop, else the selection, else from the playhead, with a run-up that never starts before zero, and cuts only the tested difficulty to its window; a chord shown at the length the game plays — checked against the game's own conversion — its tail dragged as one length for every note in it and undone in one step, and a shorter chord note's handle grabbed where it is drawn |
| `beatbyte-ml` | 14 | The model registry's well-formedness checks, SHA-256 over bytes, files and pieces, and — against a web server the test starts and an ONNX graph the test encodes by hand — the store's four refusals (wrong bytes, short reply, oversized reply, cancel) leaving nothing behind, the runtime's bit-identical repeat runs on its pinned pool, and its cache |
| `beatbyte-lyrics` | 67 | The transcript cleanup (stamps, tags, `(x2)`, accents, letterless words), the forced sequence with its word boundaries, the CTC Viterbi on synthetic emissions (placement, the blank between equal letters, the transcript winning over the model, errors instead of panics, a song-sized sequence in bounded time), the window plan keeping every frame once, the model's frame arithmetic, spans landing on their words with estimated words timed between neighbours, the stats against source stamps, the `words.json` round trip and the LRC export, and the confidence gate (verdict from the deltas — consensus, clean drift, stamps past the end; sprinted and endless words estimated and retimed; line fallback on the source's stamp, on the line's own span for a different edit, everywhere for a failed alignment; letterless lines not voting; the confidence floor off by default), the one-song job shared by the CLI and the game (output beside the audio, progress labels, named errors before anything is written), and the evaluation (AAE and PCO worked out by hand, the inclusive tolerance, words paired by text with coverage telling the truth, nothing-matched as an infinite error that survives JSON, the mean of songs rather than of words, each gate at its boundary, the JamendoLyrics layout read as published, and the report gate test that skips loudly without a report), and the check track (a tick that lands on its onset, ducks the song and decays; impossible onsets skipped, not clamped; the word sheet marking what the pipeline cannot vouch for), and the line anchors (stamps judged structurally rather than by a pass that may have derailed, a line's words confined between its own stamp and the next, a window widened rather than left impossible, a shift only where a pass agreed with itself, a window that closes in only then, and the number of passes a result cost, a stamp grid that stops far short of the audio read as a different edit), the stem input (a stem the length of the song accepted, one longer by a container's priming refused), the anchored pass caught when pushed to its window's edge or against the plain pass's evidence, the warp fitted through the outliers with the unsung lines told apart and the `stretched` verdict that drops them, the parked-word rule, and the keep-better rank (a confirmed verdict over an unjudged one over a failure, then how much of the song the model heard, a tie keeping the old file) |
| `beatbyte-meter` | 15 | The meter's chunking (one chunk for a short song, the last chunk pulled back to the final frame, every frame covered exactly once and keep-first on the overlaps, padding capped at the border, a prediction shorter than two borders written nowhere), the peak picker (a positive local maximum, adjacent peaks merged at their mean, downbeats onto the nearest beat and never twice, frames read as fifty a second), both merge policies (downbeats onto the analyzer's grid; the model's grid with its tempo, a silent meter changing nothing) and — through the real runtime, on a model pair hand-encoded in the test — the driver end to end over three chunks, bit-identical on repeat, a wrong-shaped answer an error rather than a panic, and `installed` refusing a store without an intact front end |
| `beatbyte-poly` | 13 | The model's framing to the reference's numbers (windows every 36 164 samples behind a quarter window of silence, the overlap trimmed from both sides, the per-window drift taken back out of every frame time), the note tracker (a struck key one note with its times, three keys struck together three notes, a blip under the minimum length nothing, a weak onset nothing, a short dip bridged and a long one ending the note, a taken sound never read twice on its key or beside it, a rise without an onset still a start), and the whole driver against a hand-encoded graph with the real model's input and output NAMES on the real runtime — two notes a fifth apart in the second window, their pitches, starts and ends, the same answer twice, and a cancelled run stopping |
| `beatbyte-telemetry` | 84 | The stored encodings (every event type, action, rating and flag round-tripping through its number, and the numbers themselves pinned — a reordered enum reinterprets every row ever written), the time conversion at the boundary (rounding, saturation, and a non-finite clock reading as no timestamp rather than as one), the detail level deciding what is written and nothing else doing so, the migration runner (a fresh store, a second run changing nothing, an older store surviving a newer build with its rows intact, a failed step leaving neither half a table nor a raised version), the store (a session coming back exactly as it went in, a sequence gap surviving because it IS the evidence of a drop, an unknown event type skipped rather than guessed at, an event unable to outlive its session, a uid claimed once so an import cannot double), the writer (a run landing, two players kept apart, an event that overtakes its own session still recorded, a full queue dropping and counting and leaving a gap, a full queue unable to wedge the shutdown, a batch committing on its own, a run the process never closed reading as one), the import (an old file becoming the same facts, completion derived the way the old readers derived it, a second pass importing nothing, a lower detail level not being an incomplete recording), the analytics (a note everybody misses rising to the top, thin evidence reported as nothing, the autopilot kept out of every reading, a generator compared only on comparable material, a bias shown as a median and a suggestion, a strum that did nothing made visible) and the exports (a comma in a title staying inside its field, an unknown time left blank). |
| `beatbyte-sync` | 54 | Every conflict case of every rule, and both devices converging: the union of two offline play logs with each run once, the attributed copy of a run beating a bare one, a remap following a player into co-player slots, an unparsable line carried once; the better score by score, accuracy and streak, a name-keyed record collapsing onto the song id, a remapped song taking its records along, a board of another version refused; the earliest date of an achievement, a remapped player bringing theirs along; the API key never published or taken, device keys never moving, the newer change per shared key, an unknown key staying local; the finished or longer copy of a telemetry session winning; one id for two people moving the later one, one name on two devices being one person the first created, the newer change of a player winning; a copied song, a deleted song staying deleted, a tombstone deleting only the content it names, one chart version generated twice becoming two versions with their sidecars, the pointer naming the newest version after the renames, two song ids keeping the older, the newer of any other file — each applied on BOTH devices and compared |
| `beatbyte` | 26 | Documentation consistency: these numbers, the version, the badges, the links, the ADR index, the achievement catalogue against its reference document (every id listed, no row for one that no longer exists, the hidden count), that every screen reading the play log on a state entry is ordered behind the reload on that same entry, the decision record's own test counts against the code it cites, the roadmap and the badge agreeing on the suite size, the harness switches, the legibility floor the lyrics evaluation quotes, the network claim against the code, the figures the rules document quotes, and the two synthesized reference tracks' chart fingerprints (at millisecond resolution, which the projection itself is tested for); and that the telemetry store stays EVIDENCE now that the statistics screen reads it — exactly one module reads it back, that module never takes a writable handle, exactly one opens a writable one, and the gate's own comment stripper does not eat a URL (a naive one would cut at the `//` in `https://`, swallow the rest of the line, and let the gate pass because it could no longer see what it forbids) |

Integration tests decode real fixture files for each supported format,
including `.m4a`, so "we support AAC" is a passing test rather than a
claim. The total is the table's sum plus one documentation example
that is compiled and run.

**These numbers are checked, not maintained.**
`apps/beatbyte/tests/docs_stay_true.rs` counts the test functions in
each crate and fails if this table disagrees, and does the same for
the version, the badges that state a fact, the ADR index, the harness
reference and every repository link in this file. Every one of those
numbers had already drifted at least once — the test count twice in a
single day — because nothing about a wrong number looks wrong.

### Harnesses

On top of the unit tests sit harnesses that run a **real build** —
window, renderer, audio thread and input pipeline included:

```bash
BEATBYTE_SMOKE_TEST=1 cargo run -p beatbyte   # boots to menu, exits 0
BEATBYTE_AUTOPILOT=1  cargo run -p beatbyte   # plays a song — must be flawless
```

The autopilot injects timestamped inputs and **fails on any miss or
overstrum**. Because judgment is input-stamp-driven, that verdict is
frame-rate independent — a hitch cannot cause a miss, so the result does
not depend on the machine. Every release must pass it.

Further modes cover multiplayer, real key presses, tap mode, the editor,
drag-and-drop import, deletion and per-screen screenshots. Full
reference, including the traps that have cost time before:
**[docs/development/harness.md](docs/development/harness.md)**.

### What is deliberately not automated

Chart *quality* is judged by ear, not by the harness. A transcription
rework once measured better on eight synthetic scenes and played
noticeably worse; it was reverted. Any change to charting is A/B'd
against the tag `chart-feel-good-20260826` on real music before it
touches a chart on disk. The harness is a regression guard, not a
verdict on how a song feels to play.

The same holds for how an effect **looks**. The star-power impact
shipped with every automatable check green — it fired on the right
note to within a frame, reached its designed values, left a tail of
exactly zero, and cleared the closest note in the library by 100 ms —
and on screen it was a whiteout that hid the score, the crowd and the
neck's own glow. Two values were twice too bright; a picture said so
in a second and no measurement had. **Pixel metrics prove a change
happened; only looking proves it is the right one.**

## Release Process

Releases follow [Semantic Versioning](https://semver.org/) and
[Keep a Changelog](https://keepachangelog.com/), with one rule specific
to this project: **the patch number rises with every user-visible
change**, in the same commit, so the version a build reports identifies
that build rather than the last release.

A tag (`v*`) is a separate act — it triggers the release workflow,
which builds and publishes native binaries for every supported
platform — and happens at milestones, covering however many patch
versions accumulated. A test fails if the manifest ever carries a
version the changelog does not describe. See
[`docs/releases/process.md`](docs/releases/process.md).

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md)
and the [Code of Conduct](CODE_OF_CONDUCT.md) first. Security issues: see
[SECURITY.md](SECURITY.md).

## Support the Project

BeatByte is free, open source and ad-free. If it made you smile:

<a href="https://www.paypal.com/donate/?business=martin.pfeffer%40celox.io"><img src="https://img.shields.io/badge/Donate-PayPal-00457C?logo=paypal&logoColor=white&style=for-the-badge" alt="Donate via PayPal"/></a>
<a href="https://g.page/r/CXgdRV3QysvxEBM/review"><img src="https://img.shields.io/badge/Review%20celox.io-on%20Google%20Maps%20%E2%AD%90-4285F4?logo=googlemaps&logoColor=white&style=for-the-badge" alt="Review celox.io on Google Maps"/></a>

- 💛 **Donate** via PayPal: [martin.pfeffer@celox.io](https://www.paypal.com/donate/?business=martin.pfeffer%40celox.io)
- ⭐ **Rate my work** on Google Maps: [g.page/r/CXgdRV3QysvxEBM/review](https://g.page/r/CXgdRV3QysvxEBM/review)
- 🌟 Star the repo, file issues, send PRs — all equally appreciated.

## Roadmap

- [x] **M1 — Foundation**: workspace, CI, docs, minimal Bevy app
- [x] **M2 — Core domain**: chart model, timing, scoring, validation
- [x] **M3 — Audio**: decoding, playback, song clock, BPM/onset analysis
- [x] **M4 — Chart generation**: audio → analysis → playable chart
- [x] **M5 — First playable**: five lanes, hits, scoring, combos
- [x] **M6 — Game feel**: particles, shake, lighting, feedback
- [x] **M7 — UI**: menus, song browser, settings, calibration, results
- [x] **M8 — Controllers**: gamepads, guitar controllers, remapping
- [x] **M9 — Local multiplayer**: 2–4 players, versus & co-op
- [x] **M10 — Themes**: Garage, Punk, Metal, Stadium, Psychedelic, Cyber
- [x] **M11 — Chart editor**
- [x] **M12 — Packaging**: .dmg, portable builds, AppImage
- [x] **M13 — Polish pass**

## Legal

BeatByte is an original work inspired by the classic guitar rhythm game
genre. It contains no copyrighted assets, music, artwork or trademarks from
any commercial rhythm game. All bundled assets are original, procedurally
generated, or appropriately licensed (CC0 / public domain / OFL) — see
[`docs/development/asset-licenses.md`](docs/development/asset-licenses.md).

### What leaves your machine

Three things, each only when you ask for it.

**Gameplay telemetry is not one of them.** BeatByte records what you
play into a database beside your scores and it never goes anywhere:
no upload, no account, no identifier beyond the local roster's own
number. No microphone audio is stored — a sung note becomes a cent
error and a grade, and the samples are gone by the next frame — and
no key is recorded that BeatByte is not itself bound to. `TELEMETRY`
in Settings sets how much (`OFF` · `RESULTS` · `ACTIONS` ·
`DIAGNOSTIC`); `OFF` opens no store at all.

Pressing **L** in the song browser sends the **artist and title** of
that one song to [lrclib.net](https://lrclib.net) to look up karaoke
lyrics. No account, no key, no identifier — and no lyrics are stored
in this repository, because song lyrics are copyrighted. A found
`.lrc` is cached beside your own audio file.

Pressing **D** opens a field to add a song by name; `Enter` searches
the internet for what you typed there. New imports do not request finished
charts from Encore/Bridge. The **typed text** goes to
`yt-dlp` on your machine, which asks
YouTube; the recording it fetches is charted and lands in your library
like any other import. It runs in the background — keep playing, and
it lands when it lands; the panel at the bottom of the screen says
where it is. Nothing is fetched until you press the key, and
the game ships no downloader of its own — `yt-dlp` is a program you
install and it is the only thing that talks to YouTube. ⚠️ Downloading
from YouTube is against its terms of service; what you fetch and from
where is your call, as it is with any tool on your machine.

**AI SEARCH** (Settings, **on by default** — which reads as *use it
when there is one to use*) lets a model help that search pick which
recording to fetch. It is sent the **candidate titles** — no audio, no
lyrics, nothing about you — and answers with a number. Where it runs
is whatever your machine has: the **Claude Code CLI** if it is
installed (already signed in, so no key is stored anywhere), otherwise
an **API key** you put in Settings or export as `ANTHROPIC_API_KEY`.
With neither it never runs, the row in Settings says so, and nothing
is sent anywhere; the search still works, ranking recordings on their
length and their own titles.

**Room Stage** (Settings → ROOM LIGHTS, **off by default**) is the
one request left, and only if you switch it on and write an address: while a song plays it posts the beats you hit to a
light service **on your own network**, at the address in your
`settings.json` and nowhere else. Outbound only, no cloud, no
account; with it off — which is how it ships — nothing is sent.

**The microphone** is read, not sent. While a song plays on the 3D
stage the game opens the machine's default audio input and reduces
what it hears to two numbers — a level in dBFS and a tempo in BPM —
for the two monitors on the PA stacks. The samples are reduced on the
thread that receives them and are never written, kept or sent; the
input closes when the song screen closes. No input device, a refused
permission, a silent device: the monitors do not exist. (`cpal`, the
input library, is the one rodio already plays through.)

**Local ML models** are the third and last thing. The code exists only
in builds with `--features ml` — **the release downloads carry it;
`cargo run` does not** — and even there the game's learned features run
on models stored on your machine, and a model gets there **once, when
you ask for it**: confirm the LYRICS MODEL row in SETTINGS (or run
`beatbyte-cli models install <id>`), and the file comes from a release
asset of this repository at a URL, size and SHA-256 that are compiled
into the build. Nothing is fetched on its own, no manifest is
consulted, a download can be stopped from the same row, and a file
that does not match its hash is refused and deleted. Four models are
registered: `wav2vec2-base-960h` (378 MB, Apache-2.0), the English
acoustic model behind the lyric aligner (`K` in the song browser,
`beatbyte-cli align`); and the *Beat This!* pair behind the meter —
`beat-this-mel` (0.3 MB) with `beat-this` (83 MB) or `beat-this-small`
(11 MB), all MIT. The archived native generator can use this meter;
new audio imports instead require the separately registered `tools/song-chart`
runtime. Its explicit setup installs Beat This!, note detection and instrument
separation models in its own local environment. Imports never download models
or upload audio. See [setup](docs/audio/song-chart-prototype.md).
Aligning or metering a song sends nothing anywhere: the audio, the
lyrics and the results stay beside the song.

**Every song plays at the same level.** An import measures its
file's loudness (EBU R128, on the channels you hear) and true peak
and writes `<audio>.loudness.json` beside it; the game levels the
song to −16 LUFS under a −1 dBTP ceiling with no limiter, beside the
MUSIC VOLUME setting (LOUDNESS MATCH turns it off). The same
measurement checks what the file can resolve — where its spectrum
ends, clipping, sample rate, bitrate — and a poor or fair file is
imported with a warning; the song list's AUDIO column carries the
verdict (`OK` / `FAIR` / `POOR`, sortable, poor first) and the detail
line names the reason.
`beatbyte-cli loudness <folder> --all --write` levels an existing
library (`docs/audio/loudness.md`).

Nothing else ever goes out. There is no telemetry, no update check
and no crash reporting.

The archived **Bridge bulk tools** in `tools/bridge-bulk/` are separate from the
game. Their chart downloader is disabled. The remaining catalogue/research
utilities can still ask `api.enchor.us` and `api.deezer.com` for catalogue data
when explicitly run; the game never runs them.

## License

[MIT](LICENSE) © 2026 [Martin Pfeffer](AUTHORS.md)
