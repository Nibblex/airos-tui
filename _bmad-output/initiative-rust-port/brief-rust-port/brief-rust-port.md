---
title: "airos-tui in Rust"
template: brief
version: 1.4.0
status: final
created: "2026-12-12"
updated: "2026-12-12"
sources: [README.md, docs/design.md, AGENTS.md, _bmad-output/initiative-rust-port/research/rust-anything-analyze.md]
---

# airos-tui in Rust

## Executive summary

airos-tui configures Ubiquiti airMAX antennas (airOS 8 and airOS 6) from a terminal, doing exactly what each antenna's own web does. Today it is a Python program that needs Python and `dialog` on the host. This rewrite makes it one Rust executable with its own terminal interface: nothing else to install, a start measured in milliseconds rather than half a second, and the compiler's checks before anything runs.

It serves the maintainer, who uses it daily on a uConsole in the field, and anyone who wants it. What it does to an antenna stays exactly the same, proved unit by unit with rust-anything against the Python version; the screens are redesigned freely for the new interface. The simulator the tests rest on is ported too.

v1 is everything airos-tui 2.1.1 does, on Linux (aarch64 and x86_64), distributed as binaries in each GitHub release and on crates.io. When it matches the Python version, the Python version is retired. Windows and macOS come after.

## Problem

airos-tui works, but it is a Python program: it needs a Python 3.10+ interpreter and `dialog` or `whiptail` on the host, starts in about 0.5 s and takes about 30 MB of memory on the maintainer's uConsole (measured 2026-11-16), and a type error only shows up when that code path runs. The maintainer wants Rust's performance and safety for it.

Most of its time is spent waiting for the antenna's answers, which Rust does not shorten: the gain is in starting up, memory, the live screens (graphs, stations, airView) and the checks the compiler makes before anything runs.

## Solution

A Rust rewrite of airos-tui: one executable with its own terminal interface, so nothing else has to be installed, neither Python nor `dialog`. To each antenna it does exactly what the Python version does: the same requests, the same keys and values, the same validations and the same steps (test mode, backups, first setup, firmware update).

It is built one unit at a time with rust-anything: each unit records what the Python does, and replaces it only when every recorded case matches and `rust-anything gate` passes. That covers the behavior. The screens are redesigned freely for the new interface, so they get end-to-end scenarios of their own in tmux. The simulator, an HTTP server, is ported as part of the program and checked against the Python one with rust-anything's recordings of its answers. When the Rust version does everything the Python one does, the Python version is retired.

## What makes it different

- **Against staying in Python:** no interpreter or `dialog` to install, a start in milliseconds, and errors the compiler catches instead of the user.
- **Against a rewrite from scratch:** each piece is proved against the Python version's recorded behavior before it replaces it, so the work of matching each web's details (2,243 checks today) is not lost on the way.
- **Against the antenna's web or UISP:** a terminal tool that writes the configuration exactly as the web does, in one binary for a small device such as the uConsole, over SSH or the console.

## Who it serves

- **The maintainer**, on a uConsole (Raspberry Pi CM4, aarch64, a terminal and no desktop), configuring airOS 8 and airOS 6 antennas in the field over SSH or the console.
- **Anyone who wants to install it**: people who configure Ubiquiti airMAX antennas from a terminal and today install it from PyPI or GitHub.

## Success criteria

- **SC-1 — Same behavior:** every unit passes `rust-anything gate`, and what the program sends to and reads from an antenna matches the Python version's, before the Python one is retired.
- **SC-2 — Nothing else installed:** one executable; no Python interpreter, `dialog` or `whiptail` needed.
- **SC-3 — Runs on the uConsole:** Linux on aarch64, the maintainer's daily device.
- **SC-4 — Fast start:** `airos-tui --version` in under 50 ms on the uConsole, against about 490 ms today.
- **SC-5 — Safety the compiler checks:** no `unsafe` in the project's own code, and `cargo clippy -D warnings` clean.

## Scope

- **In v1:** everything airos-tui 2.1.1 does, with the same behavior toward the antennas; Linux on aarch64 and x86_64; its own terminal interface, redesigned freely; English and Spanish; the simulator.
- **Out of v1:** Windows and macOS (several parts are Linux-only today: the discovery's raw sockets for CDP and LLDP, the ARP table from `/proc`, the interfaces' addresses by ioctl); new features toward the antennas before the Rust version matches the Python one.
- **Distribution:** binaries for each platform in every GitHub release, and `cargo install airos-tui` from crates.io (the name was free on 2026-12-12). PyPI stays at the last Python version.

## Vision

- Windows and macOS.
- New features toward the antennas, once v1 matches the Python version.

## Assumptions

- The last Python release on PyPI says where the Rust version is, so that whoever runs `pipx upgrade airos-tui` finds it (Scope, Distribution). To settle when the Python version is retired.
