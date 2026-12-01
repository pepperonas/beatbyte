# The 2026 look: picture, light, motion

Status: IN PROGRESS since 2026-11-29 (0.20.1 to 0.20.14); the state on
2026-12-01 is below, the step-by-step record in `docs/ROADMAP.md`.
Commissioned by the player: the game holds 60 fps on the 2015 MacBook Pro
in PERFORMANCE; now make it look and move like a 2026 release.

## Where it stands (2026-12-01)

| Stage | State | What shipped |
|---|---|---|
| 0 Room and look board | partly | `tools/look-board.sh` and offscreen pictures (`BEATBYTE_SHOT_OFFSCREEN`) on the M1. Not done: per-pass GPU timings, the far point lights at 120 Hz, the board on the 2015. |
| 1 Image | partly | 0.20.1–0.20.2: the grade inside tonemapping and the vignette. Not done: moods the song drives, bloom retune, grain and edge aberration, SMAA measurement. |
| 3 Neck, notes, hit | **closed** | 0.20.3 turned gems; 0.20.4 the hit (shock wave, streaked sparks, sprung receptor); 0.20.5 the sustain as a band of light; 0.20.6 the charged neck under Hype; 0.20.7 streak and miss answers; 0.20.8 fret wires, inlays, ringing strings. The player judged the lane colours readable; the contrast was not re-measured. |
| 6 Interface motion | mostly | 0.20.9 `motion.rs` tokens, rolling score, landing multiplier, needle inertia, breaking streak; 0.20.10 staggered rows and a gliding selection in every list; 0.20.11 the results reveal with stars; 0.20.12 the stage idling behind the main menu. Not done: screens handing over shared elements; the older pops moved onto the tokens. |
| 2 Light | partly | 0.20.13 the staged show (calm, drive, peak from the chart's note density, a blackout before a drop); 0.20.14 the room's environment map baked on the CPU. **Contact-shadow decals were tried and taken out**: from the player's camera they changed nothing (see the roadmap). Not done: beams as a shader, softer shadow edges. |
| 5 Camera and staging | not started | |
| 4 People | not started | |
| 7 Finish | not started | |

What none of it has been checked against yet, and the next session
should not assume:

- **The 2015 MacBook Pro**: no build since 0.20.0 was installed or
  photographed there, so neither budget in "Rules for every stage" has
  been measured for any of these stages.
- **Frame rates on the M1**: every picture was taken offscreen while the
  machine ran at loads of 20 to 100 from other work; no frame-time
  number from these sessions is the game's.
- **Motion**: rolling numbers, springs, sweeps on the beat, the pulses on
  a held note and the filaments under Hype are proven by tests and seen
  in stills only.
- **`docs_stay_true`** fails locally on two counts that are not this
  work's: the `beatbyte-audio` test count (a parallel session's
  uncommitted files) and the docs page count (an untracked page under
  `docs/planning/`). CI decides for the repository.
- The autopilot verdict was taken once, at 0.20.11, on a scratch copy of
  one song (358 of 358 perfect).

## Where the picture stands

- One HDR stage camera with bloom, TonyMcMapface tonemapping, distance
  fog, one shadow map, 4x MSAA on capable machines. No colour grading,
  no ambient occlusion, no image-based light, no post pass of our own,
  no custom shader (`assets/shaders/` is empty).
- Surfaces are generated PBR tiles (deck, tolex, metal). Notes are a
  flat face in a rim. Beams are additive mantles. People are built from
  primitives and move by forward kinematics.
- The HUD and the menus are well ordered but mostly static: values
  change by replacement, screens change by a 0.25 s fade.
- Budget facts (`docs/perf/baseline.md`): on the M1 at 120 Hz the FULL
  look draws about 80 fps, and the room's far point lights are most of
  that; MSAA is free there. On the 2015, MINIMAL has 5 ms of room at
  the median, PERFORMANCE holds 60 with the render scale working.

So a "triple-A" picture here is not more polygons. It is five things the
game does not have yet: a graded image, light that comes from the room,
surfaces that answer that light, motion with weight, and an interface
that moves. Most of them cost little GPU time when built with care.

## Rules for every stage

1. **A budget before a feature.** 2015 PERFORMANCE: p99 at or under
   16.7 ms under vsync, render scale no lower than today. M1 FULL: at
   least 595 frames per 5 s window at 120 Hz. A stage that breaks a
   budget ships behind FULL only, or not at all.
2. **Measured under vsync, photographed on both Macs** (engine
   screenshots at fixed song times), and looked at. The autopilot
   verdict says nothing about pixels.
3. **The neck is a reading surface.** No effect may lower the contrast
   of a note against the board, move the hit line, or blur the lanes.
   No motion blur and no auto exposure on the neck, ever.
4. **Three tiers, one art direction.** MINIMAL gets what is free
   (meshes, textures, animation curves, HUD motion). PERFORMANCE adds
   what costs no extra pass (grading inside tonemapping, baked
   occlusion, image-based ambient). FULL adds the passes.
5. **Every new pipeline is drawn dark from the first frame** (the Hype
   aura lesson), and a new shader layout gets a warm-up at song load.
6. **REDUCED FLASHING stays binding**, and a new REDUCED MOTION setting
   switches off camera moves and interface travel.
7. Assets stay original and generated. No model, texture or animation
   from outside.
8. Bevy 0.19 API claims below are to be checked against the engine
   source before a stage starts; several are from memory.

## Stage 0: Room in the frame, and a way to judge pictures

- Per-pass GPU timings in the bench (render diagnostics), so a stage's
  cost is read per pass and not guessed from the frame time.
- The far point lights: give each a range that ends where it stops
  mattering, turn the ones that only tint a wall into emissive
  surfaces, and cap lights per cluster. Target: FULL at 120 Hz on the
  M1 before anything is added.
- A look board: twelve fixed moments (count-in, verse, dense run, hit,
  sustain, star power on, hype 4, miss, pause, results, menu, browser)
  recorded by `tools/shot-check.sh` on both Macs. Every later stage is
  judged against it side by side.

Done when: the M1 holds 595 frames per window in FULL, and the board
exists for both machines.

## Stage 1: The image

- Colour grading in the tonemapping step (costs nothing): a base grade
  with lifted blacks in the haze, a cool shadow and warm highlight
  split, and three moods the song drives (verse, chorus, star power)
  blended over a bar.
- Bloom retuned to an energy-conserving setting with a higher
  threshold, so that only emitters glow and white text does not.
- One post pass of our own in FULL: vignette, fine film grain, a trace
  of chromatic aberration at the frame's edge only. PERFORMANCE gets
  the vignette as a UI-layer gradient.
- Anti-aliasing: keep MSAA where it is free; measure SMAA for the
  specular shimmer on rails and strings.

Done when: the twelve board frames read as one film, and the two
budgets hold.

## Stage 2: Light from the room

- A generated environment map (a small cube baked at song load from
  the venue's own colours and rig) as ambient and reflection source.
  Chrome, lacquer and gems then mirror a room in place of a flat grey.
- Contact: baked occlusion cards under people, cabinets and stacks in
  every tier; screen-space ambient occlusion in FULL if it measures
  under 1 ms on the M1.
- Beams as a shader: noise that drifts through the cone, soft fade
  where a beam meets geometry, intensity that falls off along the
  length. Replaces the plain mantles. Volumetric fog proper is measured
  once and kept only if FULL still holds its budget.
- Softer shadow edges on the one shadow map.
- Light show, second version: cues written from the song's structure
  and energy (the analysis already has both). Palettes per section, a
  blackout before a drop, sweeps on the beat, a held look in a quiet
  verse. Today's show reacts; this one is staged.

Done when: a verse and a chorus of the same song look like two lighting
states of one show, and the deck reflects the rig.

## Stage 3: The neck, the notes, the hit

This is where the player looks nine tenths of the time, so it gets the
most care and the strictest readability checks.

- Gems as real bevelled bodies: domed cap, metal collar, a rim that
  catches the environment, an inner glow that answers the lane light.
  Star and hammer-on variants keep their conventions.
- The hit, in layers that each last a different time: a one-frame
  flash, a ring that runs out along the board, sparks stretched along
  their velocity, embers that drift up, light spilled onto the neck,
  the receptor squashing and springing back.
- Sustains as an energy ribbon with a scrolling core, wobbling with
  the whammy bar.
- Star power changes the neck's material (a charged surface, current
  running along the rails) and does not merely tint it.
- Streak milestones: a pulse down the board and a short camera push.
  A miss: a brief loss of saturation and a string that buzzes.
- The board itself: inlays, fret wires with a highlight, strings that
  visibly vibrate after a strum.

Done when: contrast of every lane colour against the board is no lower
than today's measured value, and a hit frame holds up as a still.

## Stage 4: People

- Art direction: backlit figures in haze, read by silhouette and rim
  light. This is a style that a small team can carry to a high finish;
  faces and cloth detail are not.
- Bodies as generated skinned meshes (lofted sections with smooth
  joints) in place of stacked primitives.
- Animation in layers: a beat-locked base, inverse kinematics for
  hands on the instrument, drum strokes taken from the song's onsets,
  anticipation and follow-through, spring motion on hair and straps.
- The crowd: instanced, animated in the vertex shader, varied in
  height and timing, hands up and lights out as Hype rises, a wave on
  a full phrase.

Done when: ten seconds of the band with the HUD hidden read as people
playing this song.

## Stage 5: Camera and staging

- A camera that lives: slow breathing, a small push on the beat at
  high Hype, a field-of-view kick when star power fires. Amplitudes
  bounded by a test so the hit line never moves on screen.
- Song intro: the count-in plays over a short move from the room onto
  the neck. Outro: a pull back, and the results appear over the live
  stage.
- Depth of field on the far stage in FULL, with the neck exempt.

## Stage 6: The interface in motion

- HUD: rolling digits, a multiplier ring on a spring, a needle with
  inertia on the rock meter, liquid in the star power tube, a streak
  that breaks visibly.
- Menus: rows that enter staggered, a selection that glides between
  rows, screens that hand over shared elements, the stage idling
  behind the main menu.
- Results: the score counts up, stars land one after another on the
  beat of the outro.
- All of it through `ui_kit` and `menu_list`, as timing tokens (three
  durations, two curves), so that no screen invents its own motion.

## Stage 7: Finish

- One instanced particle path for flames, sparks and embers.
- A governor that drops effect layers before the render scale drops.
- The look board re-recorded on both Macs, README screenshots, the
  product page's pictures, `docs/ui/3d-stage.md`, the baseline tables.

## Order and size

| Stage | Sessions | Reaches |
|---|---|---|
| 0 Room and look board | 1 | all |
| 1 Image | 1–2 | all, post pass FULL |
| 3 Neck, notes, hit | 3 | all |
| 6 Interface motion | 2–3 | all |
| 2 Light | 3 | PERFORMANCE in part, FULL |
| 5 Camera and staging | 1–2 | all |
| 4 People | 4–5 | all |
| 7 Finish | 1 | all |

The order puts what the player sees every second first (image, neck,
interface) and the largest piece of work (people) late. Each stage is a
patch release of its own with its measurements.

## Open decisions

1. **The M1's target in FULL: 120 Hz or a steady 60.** Recommended:
   120, with LIMIT TO 60 FPS as the player's own choice. It keeps the
   budget honest and Stage 0 pays for it.
2. **People: silhouette style or detailed characters.** Recommended:
   silhouette. Detailed characters without bought assets would look
   worse than what they replace.
3. **What the 2015 gets.** Recommended: everything in the "all" rows
   plus the PERFORMANCE parts of Stage 2; FULL stays an option there
   and not the default.
