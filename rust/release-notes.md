The first version of airos-tui in Rust: one file for Linux on aarch64 or x86_64, with nothing else to install, neither Python nor `dialog`.

**It only searches.** It lists the airOS antennas of your networks, or of an address or a range, with no login and as the Python version does, in English and Spanish:

```sh
./airos-tui --discover                          # Ubiquiti discovery, CDP and LLDP (these two need root)
./airos-tui --active-scan                       # also the antennas with discovery off, by their web
./airos-tui --discover --target 10.3.0.0/24 --json
```

**It has no screens yet.** To connect to an antenna and configure it, use airos-tui 2.x, the Python version, which is still the one to install: `pipx install airos-tui`.

`airos-tui-simulator`, an antenna to try it with, comes too.

## Install

In an empty folder:

```sh
arch=$(uname -m)                                  # aarch64 or x86_64
curl -fLO "https://github.com/Nibblex/airos-tui/releases/download/rust-v0.1.0/{airos-tui-$arch,airos-tui-simulator-$arch,SHA256SUMS}"
sha256sum -c --ignore-missing SHA256SUMS &&
  install -m 755 airos-tui-$arch airos-tui &&
  install -m 755 airos-tui-simulator-$arch airos-tui-simulator
./airos-tui --version
```

Or with Rust 1.97 or newer and a C compiler, which installs both commands from the branch where this version is written:

```sh
cargo install --locked --git https://github.com/Nibblex/airos-tui --branch rust-port airos-tui
```

Both commands have the names of the Python version's. In a folder of your `PATH` they can take their place: `airos-tui --version` says which one runs (2.x is the Python one).

## What differs from 2.x

- An antenna whose HTTPS only speaks an old TLS (1.0, 1.1, or 1.2 without ECDHE and AES-GCM or ChaCha20) is not opened over HTTPS: the search says so.
- The released binaries resolve only the names of DNS and of `/etc/hosts`, where one written with capitals is not found. Give the IP of any other, such as `antenna.local`. With no network, a name takes 5 s to fail.

The whole list: [docs/design.md](https://github.com/Nibblex/airos-tui/blob/rust-port/docs/design.md#where-the-rust-program-differs-from-the-python-one).

## Measures

Of this release's `airos-tui-aarch64`:

- Start (`--version`, the median of 20 runs): **TO MEASURE before publishing**
- Size: **TO MEASURE before publishing**
- Date and computer: **TO WRITE before publishing**
