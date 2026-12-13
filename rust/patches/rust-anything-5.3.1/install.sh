#!/bin/sh
# Installs rust-anything 5.3.1 with airos-tui's two fixes (AD-21), the same way on the uConsole
# and in CI: clones the upstream tag into a temporary folder, checks that the tag is still the
# commit the patches were made on, applies each patch of this folder in order with `git apply`,
# then runs `cargo install --path . --locked`.
#
#   sh rust/patches/rust-anything-5.3.1/install.sh [--test] [--root DIR]
#
#   --test      first runs each patch's own test, which fails without the patch: needs python3,
#               cargo and crates.io, and takes minutes
#   --root DIR  passed to `cargo install` (the uConsole: ~/.local; CI: a cached folder)
#
# The temporary folder goes under $TMPDIR, else /var/tmp: the build takes gigabytes, too much for
# a /tmp in memory. A rust-anything release with both fixes replaces this folder.
set -eu

repo=https://github.com/erkamyaman/rust-anything
tag=v5.3.1
commit=78a9f97d326b5f6b2ce44575b8d1cf51b8acb5db
here=$(cd "$(dirname "$0")" && pwd)

run_tests=false
root=
while [ $# -gt 0 ]; do
    case $1 in
        --test) run_tests=true ;;
        --root)
            if [ $# -lt 2 ]; then
                echo "install.sh: --root needs a folder" >&2
                exit 2
            fi
            root=$2
            shift
            ;;
        --root=*) root=${1#--root=} ;;
        -h | --help)
            sed -n '2,14p' "$0"
            exit 0
            ;;
        *)
            echo "install.sh: unknown argument: $1" >&2
            exit 2
            ;;
    esac
    shift
done
case $root in
    "" | /*) ;;
    *) root="$(pwd)/$root" ;; # the build runs in the clone
esac

work=$(mktemp -d "${TMPDIR:-/var/tmp}/rust-anything-$tag.XXXXXX")
trap 'rm -rf "$work"' EXIT
trap 'exit 130' INT TERM

git -c advice.detachedHead=false clone --quiet --depth 1 --branch "$tag" "$repo" "$work/src"
cd "$work/src"
got=$(git rev-parse HEAD)
if [ "$got" != "$commit" ]; then
    echo "install.sh: $repo's $tag is $got now, not $commit, which the patches were made on" >&2
    exit 1
fi
found=false
for patch in "$here"/[0-9][0-9][0-9][0-9]-*.patch; do
    [ -f "$patch" ] || continue
    git apply "$patch"
    echo "install.sh: applied $(basename "$patch")"
    found=true
done
if ! $found; then
    echo "install.sh: no patch in $here" >&2
    exit 1
fi

# `cargo test` with a name that matches nothing passes, and a test whose runtime is missing
# skips and passes, so each run must print its own count of passed tests, and
# RUST_ANYTHING_REQUIRE turns a missing python3 or cargo into a failure.
expect_passed() {
    count=$1
    shift
    log="$work/test.log"
    RUST_ANYTHING_REQUIRE=python3,cargo cargo test --locked "$@" 2>&1 | tee "$log"
    if ! grep -q "^test result: ok\. $count passed; 0 failed" "$log"; then
        echo "install.sh: expected $count passing tests from: cargo test $*" >&2
        exit 1
    fi
}
if $run_tests; then
    # 0001: gate reads the flattened stamp; 0002: bindings of a name ending in `_`.
    expect_passed 2 --lib -- --exact \
        gate::guard_tests::a_crate_whose_last_gate_file_was_written_by_gate_is_left_out_of_size \
        codegen_py::tests::the_bindings_of_a_name_ending_in_an_underscore_pass_the_snake_case_lint
    expect_passed 1 --test native -- --exact a_bridged_pyo3_crate_passes_clippy
fi

if [ -n "$root" ]; then
    cargo install --locked --path . --root "$root"
else
    cargo install --locked --path .
fi
