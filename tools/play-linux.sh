#!/bin/sh
set -eu
cd "$(dirname "$0")"
export BEVY_ASSET_ROOT="$PWD"
exec ./halidom
