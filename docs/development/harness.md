# The verification harnesses

BeatByte ships with harnesses that run a **real build of the game** —
window, renderer, audio thread, input pipeline and all — and report a
pass or a fail. They are part of the test suite, not a debugging
convenience: a change that touches gameplay, timing, input or state
flow is not done until the relevant one has run.

All of them are switched on with environment variables, so nothing
about them is compiled into a normal build.

## Quick reference

| Variable | Value | What it does |
|---|---|---|
| `BEATBYTE_UNCAPPED` | set | Renders without vsync (measurement only): frame times become real cost instead of display pacing. Combine with `BEATBYTE_FPS=1`. |
| `BEATBYTE_LITE_VENUE` | `on` / `off` | Overrides the lighter venue Intel Macs get (no fog machine, no haze sheets, one LED-wall row, only the front row of the crowd and no cards): `on` shows it on Apple silicon, `off` gives an Intel Mac the full room — to measure or photograph the difference. |
| `BEATBYTE_SMOKE_TEST` | set | Boots to the menu and exits 0. The cheapest proof that nothing panics on startup. |
| `BEATBYTE_AUTOPILOT` | set | Plays a song perfectly. **Exits non-zero on any miss or overstrum.** |
| `BEATBYTE_AUTOPILOT_SONG` | index or title substring | Which song to play (default: the first in the library). |
| `BEATBYTE_AUTOPILOT_PLAYERS` | `2`…`4` | Local multiplayer run. |
| `BEATBYTE_AUTOPILOT_DIFFICULTY` | `easy`…`expert` | Which difficulty to play (default: medium). Unknown names and difficulties the song does not offer fail loudly. |
| `BEATBYTE_AUTOPILOT_LOOP` | `<from>,<to>` | Arms the practice section loop (seconds) and verifies it: song time must wrap twice and the section's notes must reopen for judgment. |
| `BEATBYTE_AUTOPILOT_FAIL` | set | The fail drill: plays nothing, switches No Fail off in memory for the run, and passes only if the rock meter emptied, the run is marked failed and the history line says not completed. The one automated path through the failure flow. |
| `BEATBYTE_AUTOPILOT_SPEED` | `50`…`150` | Plays the run at that practice speed (percent) and verifies mid-run that song time advances at the rate — slope over 8+ wall seconds, ±5 %. |
| `BEATBYTE_AUTOPILOT_RATE` | `1`…`5` | Results-feedback drill: presses the real digit key (and RIGHT when the chart has a parent version), then reads the STORE back through the writer's one synchronous call and verifies the feedback landed — and finally presses Enter and verifies the navigation lands on the song browser (supersedes the end-of-song verdict in this variant). |
| `BEATBYTE_AUTOPILOT_PAUSE` | set | Mid-song pause-menu drill with real keys: pause, step to the SFX row, adjust down and back up (checked against the exact clamp model), resume — then the run must still finish flawlessly. With the value `restart`: pause, walk to RESTART SONG, confirm; the run must be playing again with its clock set back, and finish flawlessly. |
| `BEATBYTE_AUTOPILOT_MUTE` | set | Silences the test run, for this process only. Mute is remembered per situation (browsing / playing / test run) in the settings; this overrides the test run's remembered answer WITHOUT writing it, because leaving the pause menu saves the settings and one harness run must not leave mute in the player's file. The in-game `M` toggle still works, and the moment it is pressed the variable steps aside and the choice is saved like any other. |
| `BEATBYTE_AUTOPILOT_KEYS` | set | Presses real `KeyCode`s instead of feeding timestamped inputs, exercising `InputMap` resolution and gameplay routing exactly as a human would. |
| `BEATBYTE_AUTOPILOT_LEFTY` | set | Plays as a left-handed player without touching the roster: the first highway and the stage guitarist are mirrored, and with `BEATBYTE_AUTOPILOT_KEYS` the keys are pressed where the lanes are ON SCREEN (A for orange). Only read while `BEATBYTE_AUTOPILOT` is set. |
| `BEATBYTE_AUTOPILOT_NO_STRUM` | set | Fret presses only, no strum. Proves tap mode is really on (and, with tap off, that it is really off). |
| `BEATBYTE_AUTOPILOT_EDIT` | set | Opens the editor on a SCRATCH COPY of a song's chart (`BEATBYTE_AUTOPILOT_SONG` picks it; the real chart is checked byte for byte afterwards) and runs the keyboard cycle (add, undo, redo, move, batch, star-power phrase, save as `chart.v2.json`), then the mouse cycle through the real pointer code with an injected position — click to place (snapped), drag to move in time and lane, drag the tab for the length, box select, the right-click menus (on space, on a note; a click beside a menu only closes it; the menu's Delete), Cmd+wheel zoom around the pointer, copy and paste at the playhead, the time field typed through real key events (Enter must not also start playback), a star-power phrase (Y), a difficulty switch (Q) that must leave the other difficulty untouched, a note under a held tail that must be warned about with W jumping to it, a real window-close request with unsaved edits that must only warn, and undo back to the start — then a four-second audition that must tick the metronome, then a 0.8 s loop at 50 % that must wrap, never run past its end, and advance at half the wall's pace in BOTH the song clock and the music thread's own position — and finally a playtest (F5) of a few notes from 5 s on, which must hit every note, begin at its window rather than at the top of the song, write no history line, touch no best score, open no telemetry session, and come back to the editor with the same playhead, selection and browser difficulty. `BEATBYTE_AUTOPILOT_DIFFICULTY` picks the difficulty edited. With `BEATBYTE_SHOT_DIR` it photographs the box being drawn (`beatbyte-editor-box.png`), the menu open on a note (`beatbyte-editor-menu.png`) and the loop playing (`beatbyte-editor-loop.png`). |
| `BEATBYTE_AUTOPILOT_LIBRARY_MOVE` | folder | Moves the library to that folder through the same steps as SETTINGS > LIBRARY (choose, confirm, copy, switch, delete the old copy) and passes only when the game switched, every file arrived with the checksum it left with, and nothing copied stayed behind. ⚠️ Run it with `HOME` pointed at a scratch folder holding a scratch library — it moves whatever library that HOME has. |
| `BEATBYTE_AUTOPILOT_DROP` | set | Injects a drag-and-drop import and then plays the imported chart — the only check that covers `import.rs`, which the CLI path does not. |
| `BEATBYTE_AUTOPILOT_ALIGN` | title substring | Drives the browser with real arrow keys to the song and presses the real `Ctrl+K`: the alignment runs off the main thread, and the run passes only when the status row reports it written AND `<song>.words.json` sits beside the audio. Needs the model installed and an `.lrc` beside the song; every refusal a player would see fails the run with that line. |
| `BEATBYTE_AUTOPILOT_TASTE` | title substring | Drives the browser with real arrow keys to the song and presses the real `Ctrl+T`, then checks that what came out is actually a blind test: two DIFFERENT charts, both sides scheduled, one shared window. The run then plays both sides; on the results screen a real `RIGHT` names the second one and the run passes only when the STORE carries the pairwise verdict against the first side's hash. Needs a song folder holding at least two chart versions. ⚠️ Name the song EXACTLY: a `[GS]` twin's title contains its original's, and an exact match is what reaches the original (a substring reaches the twin, which has one chart version and no test to build). |
| `BEATBYTE_AUTOPILOT_TWINS` | set | Lets an autopilot run do the stem work for the songs it imports (the drop drill): the in-place chart upgrade, and a `[GS]` twin, which only this switch still makes. Off by default under the autopilot because a stem separation saturates the machine for two minutes and the clock-teleport rule false-fails under that load; a player's own import is upgraded whenever `demucs` is there. |
| `BEATBYTE_AUTOPILOT_VOCALS` | set | Lets an autopilot run make vocal charts for the songs it imports. Off by default for the same reason as the twins — a separation saturates the machine for minutes and the clock-teleport rule false-fails under that load — and additionally because the kept stems are ~80 MB a song, which a test run should not spend without being asked. A player's own imports get theirs whenever SETTINGS → VOCAL CHARTS is on. |
| `BEATBYTE_AUTOPILOT_MODEL` | set | Opens the settings screen, arrows to the LYRICS MODEL row with real keys and presses the real Enter when the model is missing; passes once the row says INSTALLED. Under a scratch `HOME` this downloads the 378 MB model from the release asset (never in CI); with it installed the probe alone passes. |
| `BEATBYTE_AUTOPILOT_DELETE` | title substring | Drives the browser with real keys through the delete confirmation — arrows in the browser's sorted order to the song whose title matches (an exact title first, as the align drill does), Ctrl+Backspace to ask, `Y` to answer — and passes once THAT song, identified by its files rather than its title, has left the library. Needs a disposable song — it deletes files. (The value is the needle; `=1` matches nothing and times out, which is how this line got corrected.) |
| `BEATBYTE_LISTEN_FILE` | audio path | Not a game switch: `cargo test -p beatbyte-audio hear_a_file -- --ignored --nocapture` decodes the file and runs it through the live analyzer the PA monitors use, printing level and tempo every five seconds — the way to tell the estimator's fault from the microphone's. |
| `BEATBYTE_LISTEN_SECONDS` | seconds | Not a game switch: stretches `cargo test -p beatbyte-audio hear_the_room -- --ignored --nocapture`, which opens the real input and prints level and tempo every half second — play the song through the speakers meanwhile to measure the microphone path. |
| `BEATBYTE_LIGHTSHOW` | set | The light show runs flat out: the ceiling strobes whatever the measured level is doing and every strip fires back to back with no quiet between. For LOOKING at it — a 46 ms strobe hit inside a threshold that only holds a third of the time is a coin toss to photograph. Judgment, the threshold and the effects themselves are untouched. |
| `BEATBYTE_SHOT_DIR` | directory | Screenshots at named moments of a run. |
| `BEATBYTE_SHOT_TIMES` | comma-separated song seconds | With `BEATBYTE_SHOT_DIR`, adds one gameplay frame within a second after each listed song time (`gameplay-t17.5.png`) — the lyric lead-in, the gap countdown, a line mid-fill, whatever a change touched. A moment stays claimable for a second so a frame arrives even on a machine that stutters, but an already-photographed one steps aside: `18.8,18.87,19.0` gives three frames, which is what photographing a 300 ms effect needs. |
| `BEATBYTE_SHOT_STATE` | screen name | Boots straight into one screen, photographs it and quits. `songinfo` is the one screen the browser normally hands its content to, so for a photograph it is given the first song in the library that has a document — an empty panel would be a picture of nothing. |
| `BEATBYTE_SHOT_ROW` | row index | With `BEATBYTE_SHOT_STATE`, selects that row and holds it there — in the song browser and every list on the shared list renderer (settings, pause, main menu, about, controls, players, achievements — where the fold hides every hidden achievement, so a covered `? ? ?` row could not be photographed at all — through `HeldRow`; a shorter list ends on its last row). Held, because a resting mouse under a newly opened window moves the cursor. A scrolling list is indistinguishable from a short one until the selection moves past the fold. |
| `BEATBYTE_SHOT_VIEW` | view name | With `BEATBYTE_SHOT_STATE=stats`, opens that view (overview/timing/technique/difficulty/songs/versus) before shooting. With `settings`, selects its category (play/audio/feedback/stage/vocals/library/system/all/changed). Without it only the first of the six could ever be photographed. |
| `BEATBYTE_SHOT_SORT` | column name | With `BEATBYTE_SHOT_STATE=songselect`, activates that sort (track/artist/length/favorite; `title` still reads as track) so the active-column marker is photographable. |
| `BEATBYTE_SHOT_ACTIONS` | any value | With `BEATBYTE_SHOT_STATE=songselect`, opens the browser's action menu (every tool for the selected song), which nothing opens by itself. |
| `BEATBYTE_SHOT_HELP` | any value | With `BEATBYTE_SHOT_STATE=songselect`, opens the browser's ALL KEYS page (F1), every key for keyboard and pad. |
| `BEATBYTE_SHOT_DELETE` | any value | With `BEATBYTE_SHOT_STATE=songselect`, opens the delete dialog for the library's first song (a picture only — nothing answers it). |
| `BEATBYTE_SHOT_SEARCH` | filter text | With `BEATBYTE_SHOT_STATE=songselect` or `settings`, types that filter into the search, so the count, the first-match selection and the empty-result hint are photographable. |
| `BEATBYTE_SHOT_SETTLE` | seconds (0.6–30) | With `BEATBYTE_SHOT_STATE`, how long the screen is on display before it is photographed (default 0.6). The browser's note preview appears only after the cursor has rested for a second and the song preview has found its hook — `BEATBYTE_SHOT_SETTLE=3` photographs it. |
| `BEATBYTE_ABOUT_EXPANDED` | set | With `BEATBYTE_SHOT_STATE=about`, pre-expands the changelog section (default collapsed), so the expanded state is photographable. |
| `BEATBYTE_AUTOPILOT_MC` | comma-separated title needles | Queues the named songs as an MC set and plays it as one continuous performance — the only automated path through the DJ crossfade between songs. Combines with `BEATBYTE_AUTOPILOT_PLAYERS`. |
| `BEATBYTE_LYRICS_CORPUS` | directory | Where `beatbyte-cli lyrics-eval` finds the JamendoLyrics MultiLang corpus (`--corpus` overrides). The corpus is never in the repository. |
| `BEATBYTE_LYRICS_EVAL_REPORT` | file | A report from `beatbyte-cli lyrics-eval --out`; `cargo test -p beatbyte-lyrics --test eval_gates` then checks the plan's gates (AAE < 0.30 s, PCO@0.3 > 0.80, PCO@0.1 > 0.55) against it and fails below them. Unset, the test skips — and says so. |
| `BEATBYTE_WINDOW` | `WxH` | Pins the window size, for layout verification. |
| `BEATBYTE_FPS` | set | Reports median, 99th-percentile and longest frame time every five seconds, and lists that window's long frames (over 1.6 times the last median): seconds since start, the frame's length and its main-schedule time — a long frame with a short main time was held up in rendering, presenting or by the scheduler, not in the game's systems. A letter after it says what fell into that frame: `L` the lyric board rebuilt its line, `S` a strobe flash, `C` the song clock snapped to the audio device (each snap of 30 ms or more is also logged on its own line). |
| `BEATBYTE_BROWSER_PROFILE` | set | Logs the song browser's ordering, family grouping and visible-row paint times when those systems update. Use for locating search stalls; turn it off for final frame measurements. |
| `BEATBYTE_BENCH` | scenario name | Turns an autopilot run into a performance measurement: a 1280x720 window (full screen with `BEATBYTE_BENCH_FULLSCREEN`), every frame of the playing phase from 5 s of song time recorded, and a result file written when the phase ends — frame time avg/median/p95/p99/max, frames over 16.7 ms, main-world CPU time per frame, counts (entities, notes on screen, particles), song start, GPU, backend, resolution, the effect settings and the version. Use with `BEATBYTE_UNCAPPED=1`; `tools/bench.sh` does both, repeats the run and adds the machine and the commit. |
| `BEATBYTE_BENCH_OUT` | file | Where a bench run writes its result (default `bench-result.json`). |
| `BEATBYTE_BENCH_QUALITY` | `full`, `performance`, `minimal` or `auto` | Bench runs only: overrides the saved performance-mode setting for that process so quality comparisons do not rewrite the player's choice. |
| `BEATBYTE_FRAME_CAP` | `off`, or a wait in milliseconds | Overrides LIMIT TO 60 FPS for that process: `off` draws at the display's rate, a number is the time from one frame's start to the next on any display (16.667 is what the setting uses above 60 Hz). `BEATBYTE_UNCAPPED` wins over both. |
| `BEATBYTE_STAGE_SCALE` | `0`–`3` | Pins the stage's render scale to one step (`1.0`, `0.85`, `0.7`, `0.55` of the window's pixels) for a measuring run; the governor stays out of it and the step is not remembered. Only in PERFORMANCE MODE. |
| `BEATBYTE_GPU_PREPROCESSING` | `on` / `off` | Overrides whether Bevy builds mesh instance buffers on the GPU. The default is on everywhere. `off` switches only the mesh uniform builder, and most meshes then go undrawn — a frame under it is not the full scene, so it measures nothing a player sees. |
| `BEATBYTE_INDIRECT_DRAWING` | `on` / `off` | Overrides whether the stage camera uses GPU culling and indirect draws. The default is off on Intel Macs (it cost the 2015 MacBook's Radeon ~8 ms a frame) and on everywhere else. Unlike `BEATBYTE_GPU_PREPROCESSING=off`, both settings draw the full scene. |
| `BEATBYTE_PROBE` | comma list: `msaa`, `bloom`, `shadows`, `lights`, `spots`, `points`, `farpoints`, `nearpoints`, `hidpi`, `crowd`, `band`, `rig`, `fog`, `arcs`, `monitors`, `hdr`, `distfog`, `unlit`, `blend`, `gpupre`, `nostage`, `cpupre`, `noindirect`, `hdr2d`, `single`, `haze`, `ledwall`, `cards`, `screens` | Bench runs only: takes one cost out of the frame so its price can be read off the difference — MSAA off, bloom removed from both cameras, the directional shadow map off, every point and spot light removed (or one group of them: `spots` every spot light, `points` every point light, `farpoints` the point lights reaching 20 m or more — the room's fills — and `nearpoints` the rest, the flames and strikes), one pixel per point (windowed only; in full screen macOS keeps the native resolution), or a whole part of the stage despawned as it appears (the crowd, the band, the ceiling rig, the fog, the Hype arcs and strikes, the PA monitors). The render-path probes take HDR off both cameras (`hdr`), remove the distance fog (`distfog`), render every 3D material unlit without normal maps or clearcoat (`unlit`), hide every blended or additive 3D mesh (`blend`), turn off Bevy's GPU mesh preprocessing (`gpupre`), or switch the 3D camera off entirely (`nostage`). `cpupre` puts the WHOLE render path on CPU preprocessing (Bevy's support resource says "none", so mesh plugin, cameras and phases agree — unlike `gpupre`, the full scene is drawn), `noindirect` keeps preprocessing on the GPU but drops GPU culling and indirect draws (what Intel Macs now do by default), `hdr2d` takes HDR off the 2D camera only, and `single` runs the main world's schedules on Bevy's single-threaded executor. The hide probes `haze`, `ledwall`, `cards` and `screens` set the haze sheets, the LED-wall panels, the crowd's cards and phones, or the PA monitors and their dots to hidden every frame instead of despawning them — so, unlike `monitors`, nothing is rebuilt. ⚠️ `monitors` measures nothing: the stage respawns the monitors the frame after they are removed, so that run pays for a respawn every frame. The result names the probes. |
| `BEATBYTE_BENCH_FULLSCREEN` | set | A bench run in full screen at the display's native resolution instead of the default 1280x720 window. Only on a machine nobody is using: it takes the whole display. |
| `BEATBYTE_BENCH_GPU` | set | Adds Bevy's render diagnostics to a bench run for GPU time per frame. Off by default: the timestamps cost something themselves, and a device without timestamp queries (the M1 Pro) reports zeros, which the result writes as `null`. |

## The autopilot

```bash
BEATBYTE_AUTOPILOT=1 cargo run --release -p beatbyte
```

It plays the chart from the note data and **fails on any miss or
overstrum**. That strictness is only meaningful because judgment is
input-stamp-driven: the autopilot stamps its inputs against the song
clock, so a frame hitch cannot cause a miss and the verdict does not
depend on the machine it runs on.

Its input feed must stay ordered `.before(advance_sessions)`. Moving it
after would make the run frame-quantised, at which point Greats become
legitimate and the pass/fail line stops meaning anything.

While it plays, **the injector owns the session's inputs**: the real
device path is muted for the run, so a key, a pad button or a mouse
click at the desk cannot join in. It has to be that way for the strict
verdict to mean anything — the injector strums at most once per
pending note, so any extra strum comes from the room and shows up as
an overstrum on a run that hit every note perfectly. That is exactly
what seven of 305 recorded sessions look like, and one of them failed
a playtest that passed untouched minutes later. `BEATBYTE_AUTOPILOT_KEYS`
is the exception: there the autopilot *is* the keyboard, so the key
path stays live (and a run under it is as disturbable as a human's).

Because it is exact, it doubles as a **presentation-independence
proof**: the same song scores identically in the depth view and the 3D
stage (624 perfect, 0 miss on a real import), which is how "the renderer
cannot affect scoring" is verified rather than asserted.

### Choosing a song

```bash
BEATBYTE_AUTOPILOT_SONG=2 …                 # index into the library
BEATBYTE_AUTOPILOT_SONG="Never Gonna" …     # title substring
```

Local verification runs play imported tracks, because that is what the
game is actually used with. **BeatByte bundles no songs**, so autopilot
needs a library: on a fresh clone, materialize the synthesized
reference tracks first —

```bash
cargo run -p beatbyte-cli -- demo        # writes songs/builtin/*.wav + charts
```

— and autopilot picks them up like any imported song. (They left the
game because they are instrumentals that were shipping karaoke lyrics;
as test input a known-BPM signal is worth more than as a playlist
entry. ADR-0006, amendment.)

Keep local runs muted (`BEATBYTE_AUTOPILOT_MUTE=1`) unless you are
listening for something specific.

## Screenshots

```bash
BEATBYTE_AUTOPILOT=1 BEATBYTE_SHOT_DIR=/tmp/shots …    # along a full run
BEATBYTE_SHOT_STATE=settings BEATBYTE_SHOT_DIR=/tmp/shots …   # one screen
```

`BEATBYTE_SHOT_STATE` accepts `menu`, `songselect`, `settings`,
`controls`, `calibration`, `inputtest`, `join`, `players`, `stats` and
`achievements` (spelling is forgiving
about case, spaces, hyphens and underscores; an unknown name is rejected
rather than guessed, because silently falling back to the main menu
would photograph the wrong screen and look like a pass). It exists
because the autopilot only ever reaches the menu, the browser and the
results screen — which left the four hand-reached screens as the ones
least likely to be checked after a change.

### Did a change leave the screens alone? `tools/shot-check.sh`

```bash
tools/shot-check.sh record  /tmp/before   # BEFORE the change
# … change the code …
tools/shot-check.sh compare /tmp/before   # fails if a picture changed
```

Both halves photograph the same screens (default: settings at rows
0, 13 and 39, and the main menu; `SHOTS="settings:5 about"` picks
others) in a throwaway `HOME` and a pinned 1280x800 window, and
`beatbyte-cli shots compare` checks them pixel for pixel. **Two runs of
the same build give identical files** — by default not one pixel may
change, because a tolerance was measured against and lost: one letter
removed from a subtitle changes 0.062 % of the picture. The comparison
was seen to fail on exactly that one-letter change (the counter-check),
with the box of the changed pixels around the subtitle. When it fails,
LOOK at the two pictures: a changed picture can be the point of the
change.

Identical files took four fixes (0.18.69, 0.18.70), each found by comparing
two runs of the same build:

- **The shot waits for the tube.** The power-on effect (`crt.rs`) runs
  over the first screen, and a shot 0.6 s into a screen entered from
  boot caught its black bars and its scanline across the middle — every
  `BEATBYTE_SHOT_STATE` picture had them, and the line, landing
  somewhere else each run, read as "noise".
- **The UI scale lands exactly on its target.** `sync_ui_scale` only
  wrote when the scale was more than 0.01 off, so it stayed on whatever
  the window passed through on its way to its size: the same screen came
  out up to 8 px taller or shifted from one start to the next.
- **The window opens on the primary display.** Left to the system it
  landed on the Retina panel in one run and on the external monitor in
  the next (2560x1600 against 1280x800); screenshot runs are centred on
  the primary monitor.
- **The photographed row is held.** The pointer moves a list's cursor,
  and a window that opens under a resting mouse gets exactly that — one
  shot in five showed the wrong row. `BEATBYTE_SHOT_ROW` is re-applied
  every frame.

A picture of a different SIZE than its reference means the window
opened on the other display (Retina 2560x1600, a plain monitor
1280x800); the comparison says so instead of counting pixels.

**The README's pictures are made the same way.** `tools/mockups/shoot.sh
'"<song>"'` takes the frames from the release build (screen unlocked,
lyrics off, the window raised every 2.5 s against stale frames) into the
uncommitted `tools/mockups/raw/`, and `tools/mockups/render.sh` sets them
into the CSS mockups of `tools/mockups/mockup.html` with headless Chrome,
writing `docs/media/mockup-*.png`. `shots.txt` names which frame becomes
which picture and its caption.

**Take screenshots in a separate run from any pass/fail verdict.**
Capturing a frame stalls it long enough for the key injector to miss a
note: a song that scores 624 perfect without capture produced 16 misses
and 16 overstrums with it.

## Traps worth knowing

These all cost real time at least once.

- **Wrap long runs in `caffeinate -dis` on macOS.** Display sleep
  removes the monitor, the window closes and the run dies mid-song.
- **A locked screen makes every capture solid black** — and the run
  still reports PASS, so it reads as a rendering bug in whatever you
  just changed. Check the screen before the code:

  ```bash
  python3 -c "import Quartz; print(dict(Quartz.CGSessionCopyCurrentDictionary()).get('CGSSessionScreenIsLocked'))"
  ```

- **An occluded window renders black** — and this is the common case,
  not an edge case: a full-screen terminal in front of the game window
  is enough. Bevy's screenshot renders that window's surface, so it
  comes back solid black while the run reports PASS.

  Capture **by window ID** instead, which macOS honours regardless of
  stacking:

  ```bash
  ID=$(python3 -c "
  import Quartz
  print(next(w['kCGWindowNumber']
             for w in Quartz.CGWindowListCopyWindowInfo(
                 Quartz.kCGWindowListOptionOnScreenOnly, Quartz.kCGNullWindowID)
             if w.get('kCGWindowOwnerName') == 'beatbyte'))")
  screencapture -x -o -l"$ID" shot.png
  ```

  ⚠️ Match the **owning process**, never the window title: a terminal
  sitting in the project directory is itself titled "BeatByte rhythm
  game", and matching on the title photographs the terminal.

- **An occluded window renders black.** Screenshots of a covered window
  are not evidence of anything; two black frames are md5-identical, so
  a comparison will happily "pass". Prefer ECS-level probes to pictures
  when checking behaviour rather than looks.
- **The game rewrites `settings.json` when it exits.** Editing that file
  to set up a run only works if the game is not running and will not run
  again before the measurement — otherwise the previous session's values
  come back and the run silently tests the wrong configuration. This
  produced a "3D stage" screenshot that was actually the depth view.
- **State-entry screenshots must outlast the transition fade** (0.25 s;
  the harness waits 0.6 s).

## Related

- [Development workflow](workflow.md)
- [Gameplay rules and judgment windows](../gameplay/rules.md)
- [ADR-0004 — deterministic timing](../decisions/ADR-0004-gameplay-timing.md)

### Whammy input and audio diagnostics

Open INPUT TEST from SETTINGS. The WHAMMY percentage and highlighted bar
respond without a song or held fret. P or the Whammy tone chip toggles a
quiet continuous test tone (440 Hz at rest, about 330 Hz fully pressed),
using music volume and the browsing mute badge. Leaving the screen stops it.
During gameplay, open the debug overlay with L: WHAMMY input is the measured
bar, active is the sustain-gated pressure, and audio is the last value accepted
by the music thread. Hold a successfully hit sustain to see its wave and glow;
release the fret or bar, pause, or disconnect to clear the bend.
