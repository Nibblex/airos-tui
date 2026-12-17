#!/bin/sh
# Runs rust-anything's commands on one unit, in order, and stops at the first that fails. Each unit
# has a target folder of its own (E02's AD-33): in the one that rust-anything shares by default, a
# unit's `build` can fail because of another's, and `diff` then passes on the module of before.
#
#   sh rust/unit.sh UNIT COMMAND...
#   sh rust/unit.sh core-config build diff gate
#
# The commands run from the repository's root, which the recordings and the domains' generators name
# their files from.
set -eu

if [ $# -lt 2 ]; then
    echo "usage: sh rust/unit.sh UNIT COMMAND..." >&2
    exit 2
fi
CDPATH='' cd -- "$(dirname -- "$0")/.."
unit=rust/units/$1
shift
if [ ! -f "$unit/rust-anything.json" ]; then
    echo "rust/unit.sh: $unit is not a unit" >&2
    exit 2
fi
CARGO_TARGET_DIR=$(pwd)/$unit/target
export CARGO_TARGET_DIR
for command in "$@"; do
    echo "== $unit: rust-anything $command"
    rust-anything "$command" "$unit"
done
