#!/bin/sh
# Installs the released rust-anything 6.1.0, the same way on the uConsole and in CI: checks that
# the upstream tag is still the commit recorded here, downloads the release's archive for this
# machine, checks its sha256, and puts the binary in DIR/bin.
#
#   sh rust/install-rust-anything.sh [--root DIR]
#
#   --root DIR  the folder whose bin/ gets the binary (default: ~/.local)
#
# It installs nothing when the tag points elsewhere, when the archive is another one, or on an
# architecture with no sha256 here. The sha256 says that the archive is the one upstream published,
# not that it was built from the tag's source. Needs git, curl, tar, sha256sum, and glibc 2.34 or
# newer for the binary.
#
# For another version: change `version`, `commit` and both sha256, then refresh, record and gate
# every unit, in dependency order.
set -eu

repo=https://github.com/erkamyaman/rust-anything
version=6.1.0
commit=489969b887e6b9d2fa78944a19869a4f7675db2a
sha256_aarch64=8cc614d892c64188f751bdf020e65d5bd84c8f66f1b4e908cb8a89f331380dd5
sha256_x86_64=c4977e905bc798a7cb33a76b256a806df1af1aa6632e75b84fc00cd600dad28c

fail() {
    echo "install-rust-anything.sh: $1" >&2
    exit "${2:-1}"
}

root=${HOME:+$HOME/.local}
while [ $# -gt 0 ]; do
    case $1 in
        --root)
            [ $# -ge 2 ] || fail "--root needs a folder" 2
            root=$2
            shift
            ;;
        --root=*) root=${1#--root=} ;;
        -h | --help)
            sed -n '2,16s/^# \{0,1\}//p' "$0"
            exit 0
            ;;
        *) fail "unknown argument: $1" 2 ;;
    esac
    shift
done
[ -n "$root" ] || fail "--root needs a folder" 2

arch=$(uname -m)
case $(uname -s)-$arch in
    Linux-aarch64) sha256=$sha256_aarch64 ;;
    Linux-x86_64) sha256=$sha256_x86_64 ;;
    *) fail "no archive recorded for $(uname -s) on $arch" ;;
esac

# An annotated tag has a hash of its own: `^{}` asks for the commit it points at.
tag=refs/tags/v$version
tries=1
until got=$(GIT_TERMINAL_PROMPT=0 git ls-remote "$repo" "$tag^{}"); do
    [ "$tries" -lt 3 ] || fail "cannot read the tags of $repo"
    tries=$((tries + 1))
    sleep 3
done
got=${got%%[!0-9a-f]*}
[ "$got" = "$commit" ] || fail "$repo's v$version is ${got:-missing} now, not $commit"

work=$(mktemp -d "${TMPDIR:-/var/tmp}/rust-anything-$version.XXXXXX")
new=
trap 'rm -rf "$work"; [ -z "$new" ] || rm -f "$new"' EXIT
trap 'exit 130' HUP INT TERM

name=rust-anything-v$version-$arch-unknown-linux-gnu
curl --fail --silent --show-error --location --proto '=https' \
    --connect-timeout 20 --speed-limit 1000 --speed-time 30 --retry 3 --retry-all-errors \
    --output "$work/$name.tar.gz" "$repo/releases/download/v$version/$name.tar.gz"
got=$(sha256sum "$work/$name.tar.gz" | cut -d ' ' -f 1)
[ "$got" = "$sha256" ] || fail "$name.tar.gz has sha256 $got, not $sha256"

tar -xzf "$work/$name.tar.gz" -C "$work" "$name/rust-anything"
got=$("$work/$name/rust-anything" --version) ||
    fail "the binary does not run: it needs glibc 2.34 or newer, and a TMPDIR that can execute"
[ "$got" = "rust-anything $version" ] || fail "the archive's binary says '$got'"

# A rename, never a write over the file: OpenCode's MCP server may be running the old one.
mkdir -p "$root/bin"
new=$(mktemp "$root/bin/.rust-anything.XXXXXX")
cp "$work/$name/rust-anything" "$new"
chmod 755 "$new"
mv -f "$new" "$root/bin/rust-anything"
new=
echo "install-rust-anything.sh: $got in $root/bin"
