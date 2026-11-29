#!/usr/bin/env bash
# The look board: the same moments of the game, photographed the same
# way on every machine, to judge a change to the picture side by side.
#
#   tools/look-board.sh <dir>
#
# Environment:
#   BIN    the game binary             (default target/release/beatbyte)
#   SONG   title to play               (default "Never Gonna")
#   LEVEL  difficulty                  (default medium)
#   TIMES  song seconds to photograph  (default 8,14,20,31,45,62,90)
#   SCREENS menu screens to photograph (default "menu songselect settings")
#   Any BEATBYTE_* variable set by the caller reaches the game, so
#   BEATBYTE_BENCH_QUALITY=performance records that mode's board.
#
# Every picture is rendered offscreen (BEATBYTE_SHOT_OFFSCREEN): the
# screen may be locked, nothing is raised, and the size is 2560x1440
# everywhere. The game plays itself, muted. Frame times from such a run
# mean nothing.
#
# LOOK at the pictures. A board that only exists proves nothing.
set -u
dir=${1:?usage: tools/look-board.sh <dir>}
here=$(cd "$(dirname "$0")/.." && pwd)
bin=${BIN:-$here/target/release/beatbyte}
times=${TIMES:-8,14,20,31,45,62,90}
[ -x "$bin" ] || { echo "no binary at $bin" >&2; exit 2; }
if pgrep -x beatbyte >/dev/null; then
  echo "a game is already running: two at once photograph each other's stutter" >&2
  exit 3
fi
mkdir -p "$dir"

# Wait for a file to appear while the game runs; then stop the game.
shoot() { # <log> <file that ends the run> <timeout s> <env...>
  local log=$1 last=$2 limit=$3; shift 3
  env BEATBYTE_SHOT_OFFSCREEN=1 BEATBYTE_SHOT_DIR="$dir" BEATBYTE_AUTOPILOT_MUTE=1 "$@" \
      caffeinate -disu "$bin" > "$log" 2>&1 &
  local pid=$! waited=0
  while kill -0 $pid 2>/dev/null && [ $waited -lt "$limit" ]; do
    [ -e "$dir/$last" ] && break
    sleep 1; waited=$((waited + 1))
  done
  sleep 2
  kill $pid 2>/dev/null; wait $pid 2>/dev/null
  [ -e "$dir/$last" ]
}

failed=0
last_time=${times##*,}
shoot "$dir/gameplay.log" "beatbyte-gameplay-t$last_time.png" 400 \
    BEATBYTE_AUTOPILOT=1 BEATBYTE_AUTOPILOT_SONG="${SONG:-Never Gonna}" \
    BEATBYTE_AUTOPILOT_DIFFICULTY="${LEVEL:-medium}" BEATBYTE_SHOT_TIMES="$times" \
  || { echo "gameplay: the last frame never arrived (see $dir/gameplay.log)" >&2; failed=1; }
for screen in ${SCREENS:-menu songselect settings}; do
  shoot "$dir/$screen.log" "beatbyte-$screen.png" 240 BEATBYTE_SHOT_STATE="$screen" \
    || { echo "$screen: no picture (see $dir/$screen.log)" >&2; failed=1; }
done
ls "$dir"/*.png 2>/dev/null | sed 's|.*/||'
exit $failed
