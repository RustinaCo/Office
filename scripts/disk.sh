#!/usr/bin/env bash
# Disk helper for this repo. Usage: scripts/disk.sh [status|clean|deepclean]
set -u
cd "$(dirname "$0")/.."
APPS="Slides/deck-android Slides/deckcraft Tables/grid-android Tables/gridcraft Write/word-android Write/wordcraft"

status() {
  df -h . | tail -1
  echo "--- target dirs ---"
  for a in $APPS; do [ -d "$a/target" ] && printf "%8s  %s\n" "$(du -sh "$a/target" 2>/dev/null | cut -f1)" "$a/target"; done
  echo "--- cargo caches ---"
  du -sh ~/.cargo/registry ~/.cargo/git 2>/dev/null
}

# Drops what a rebuild recreates cheaply: host debug trees and any unstripped
# Android debug output (an unstripped .so once reached 2.3 GB).
clean() {
  for a in $APPS; do
    rm -rf "$a/target/debug" "$a"/target/*-linux-android*/debug "$a"/target/*/debug 2>/dev/null
  done
  find . -path '*/target/*' -name '*-unaligned.apk' -delete 2>/dev/null
  echo "cleaned debug artifacts"; df -h . | tail -1
}

deepclean() { for a in $APPS; do rm -rf "$a/target"; done; echo "removed all target dirs"; df -h . | tail -1; }

case "${1:-status}" in
  status) status ;;
  clean) clean ;;
  deepclean) deepclean ;;
  *) echo "usage: $0 [status|clean|deepclean]"; exit 1 ;;
esac
