#!/usr/bin/env bash
# Optional before npm run build. Audio stays outside Git, as with the login score.
# Adrift Among Infinite Stars by Scott Buckley, CC BY 4.0
# https://www.scottbuckley.com.au/library/adrift-among-infinite-stars/
# https://creativecommons.org/licenses/by/4.0/
set -euo pipefail
cd "$(dirname "$0")/../src/pages/graph"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
if [[ -n "${GRAPH_SCORE_SOURCE:-}" ]]; then
  cp "$GRAPH_SCORE_SOURCE" "$tmp/original.mp3"
else
  curl -fsSL --retry 2 https://www.scottbuckley.com.au/library/wp-content/uploads/2022/02/AdriftAmongInfiniteStars.mp3 -o "$tmp/original.mp3"
fi
echo "e26744726c5677f915d91e7d0784767a293f76ecd2ad7d4db3118c076aa12a28  $tmp/original.mp3" | sha256sum -c -
# Rotate the first eight seconds to the end and overlap the quiet tails.
# Raise quieter passages by 7 dB and limit peaks before encoding. Compensate for lookahead to preserve the loop.
"${FFMPEG:-ffmpeg}" -loglevel error -i "$tmp/original.mp3" \
  -filter_complex '[0:a]asplit=2[a][b];[a]atrim=start=8,asetpts=PTS-STARTPTS[main];[b]atrim=end=8,asetpts=PTS-STARTPTS[intro];[main][intro]acrossfade=d=8:c1=qsin:c2=qsin,volume=7dB,alimiter=limit=0.89:attack=8:release=180:level=false:latency=true[loop]' \
  -map '[loop]' -map_metadata 0 -metadata comment='Scott Buckley | https://www.scottbuckley.com.au/library/adrift-among-infinite-stars/ | CC BY 4.0 https://creativecommons.org/licenses/by/4.0/ | Crossfaded, boosted and peak limited for looping' \
  -c:a libmp3lame -q:a 5 "$tmp/adrift.mp3"
mv "$tmp/adrift.mp3" adrift.mp3
