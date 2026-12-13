#!/usr/bin/env bash
# Downloads the freely shared Bibles bundled with Aradhana from
# eBible.org into resources/bibles/. See resources/bibles/README.md.
#
# Usage: scripts/fetch-bibles.sh
set -euo pipefail

cd "$(dirname "$0")/../resources/bibles"

for id in eng-kjv2006 engwebp twiasante fraLSG \
  hin2017 mar benirv asmfb guj2017 pan ory tam2017 tel2017 kanirv mal mal2015; do
  echo "Downloading ${id}…"
  curl --fail --location --silent --show-error \
    --output "${id}_usfm.zip" "https://ebible.org/Scriptures/${id}_usfm.zip"
done

shasum -a 256 ./*_usfm.zip
echo "Done. Update the checksums in README.md, then run:"
echo "  python3 tools/gen_local_book_names.py"
echo "  cargo test --release -p sw-bible --test real_bibles -- --ignored"
