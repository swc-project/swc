#!/bin/sh
set -eu

binary=$(cd "$(dirname "$1")" && pwd -P)/$(basename "$1")
node "$(dirname "$0")/verify_swc_cli_worker.mjs" "$binary"
