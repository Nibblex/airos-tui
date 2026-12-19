"""The measures of the Rust port's PRD (O1): start, memory, live CPU and size.

    python3 tests/bench/bench.py                          # the Python version, from this folder
    python3 tests/bench/bench.py --program PATH/airos-tui # a binary
    python3 tests/bench/bench.py --only start,size --program PATH/airos-tui  # with no simulator

It runs on the computer it measures (the uConsole, for the PRD) against the simulator on
127.0.0.250:18990, in a tmux server of its own (tmux -L airos-bench): nothing leaves this
computer. It needs tmux, and dialog for the Python version. The simulator is the Python one or,
with AIROS_SIM=rust, the Rust binary (AIROS_SIM_BIN, or the debug build of rust/).

- Start (OKR-1): `--version`, the median of 20 runs; and, beside it, the time until the
  connection screen is drawn (no device given), the median of 20.
- Memory (OKR-2): the peak resident memory (VmHWM) of the program's process in the session:
  connected to the airOS 8 simulator, the graphs, airView's waveform and its waterfall, each
  for --seconds (60 by default).
- Live CPU (OKR-3): the mean CPU of the program's process on each of those screens, as a share
  of one core. airView grades it; the graphs are only reported.
- Size (OKR-4): the size of the program's file, when it is a binary.

--only start,size (or one of them) measures Start's `--version` and Size, and starts nothing but the
program: no simulator, no tmux and no screen. So are the Rust version's 0.x measured, which have no
screens.

The steps through the screens are the Python version's (its texts, in English): the Rust
version's interface is new, and its steps go here when its live screens exist (E03).
"""
import argparse
import os
import shlex
import shutil
import socket
import statistics
import subprocess
import sys
import tempfile
import time

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
HOST, PORT = "127.0.0.250", 18990
SOCKET = "airos-bench"
TICK = os.sysconf("SC_CLK_TCK")
SIZE = (91, 24)                    # a uConsole's text console
PIDS = []                          # the program's processes, to wait for at the end
ALONE = ("start", "size")          # what --only can ask for: it needs the program alone


def simulator():
    """What starts the simulator: AIROS_SIM and AIROS_SIM_BIN, as the suites read them."""
    which = os.environ.get("AIROS_SIM")
    if which in (None, "python"):
        return [sys.executable, "-m", "airos_simulator"]
    if which != "rust":
        raise SystemExit(f"AIROS_SIM={which!r}: it is unset, python or rust")
    binary = os.path.abspath(os.environ.get("AIROS_SIM_BIN") or os.path.join(
        REPO, "rust", "target", "debug", "airos-tui-simulator"))
    if not (os.path.isfile(binary) and os.access(binary, os.X_OK)):
        raise SystemExit(f"AIROS_SIM=rust: no simulator binary at {binary}")
    return [binary]


def answers():
    """Whether something takes connections at the simulator's address."""
    try:
        socket.create_connection((HOST, PORT), 0.5).close()
        return True
    except OSError:
        return False


def wait_simulator(sim):
    """Until it takes connections: nothing is measured without it."""
    for _ in range(100):
        if sim.poll() is not None:
            raise SystemExit(f"the simulator ended with code {sim.returncode}")
        if answers():
            return
        time.sleep(0.2)
    raise SystemExit(f"the simulator does not answer at {HOST}:{PORT}")


def tmux(*args):
    return subprocess.run(["tmux", "-L", SOCKET, "-f", os.devnull, *args],
                          capture_output=True, text=True, timeout=30).stdout


def screen():
    return tmux("capture-pane", "-p", "-t", "bench")


def wait(text, timeout=30):
    end = time.time() + timeout
    while time.time() < end:
        if text in screen():
            return
        time.sleep(0.2)
    raise SystemExit(f"{text!r} did not show in {timeout} s:\n{screen()}")


def keys(*k):
    tmux("send-keys", "-t", "bench", *k)


def cpu_ticks(pid):
    fields = open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split()
    return int(fields[11]) + int(fields[12])           # utime + stime


def memory_kb(pid):
    for line in open(f"/proc/{pid}/status"):
        if line.startswith("VmHWM:"):
            return int(line.split()[1])
    return 0


def cpu(pid, label, seconds):
    time.sleep(5)                                       # (its first reads)
    t0, w0 = cpu_ticks(pid), time.time()
    time.sleep(seconds)
    t1, w1 = cpu_ticks(pid), time.time()
    print(f"  {label}: {(t1 - t0) / TICK / (w1 - w0) * 100:.1f} % of one core "
          f"over {w1 - w0:.0f} s", flush=True)


def session(program, args, data):
    env = (f"XDG_DATA_HOME={shlex.quote(data)} AIROS_LANG=en AIROS_PASSWORD=ubnt "
           "ESCDELAY=50 TERM=xterm-256color")
    tmux("new-session", "-d", "-s", "bench", "-x", str(SIZE[0]), "-y", str(SIZE[1]),
         f"cd {shlex.quote(REPO)} && exec env {env} {program} {args}")
    pid = int(tmux("display", "-p", "-t", "bench", "#{pane_pid}").strip())
    PIDS.append(pid)
    return pid


def start(program):
    argv = shlex.split(program) + ["--version"]
    for _ in range(3):                  # (warm caches; and one that fails is not measured)
        subprocess.run(argv, stdout=subprocess.DEVNULL, cwd=REPO, check=True)
    times = []
    for _ in range(20):
        t = time.perf_counter()
        subprocess.run(argv, stdout=subprocess.DEVNULL, cwd=REPO)
        times.append((time.perf_counter() - t) * 1000)
    print(f"Start (OKR-1): --version in {statistics.median(times):.0f} ms "
          f"(median of 20; min {min(times):.0f})", flush=True)


def connection_screen(program, data):
    times = []
    for _ in range(20):
        t = time.perf_counter()
        session(program, "", data)
        while not any(c in screen() for c in "┌lqk"):
            time.sleep(0.01)
        times.append((time.perf_counter() - t) * 1000)
        tmux("kill-server")
        time.sleep(0.5)
    print(f"  the connection screen in {statistics.median(times):.0f} ms (median of 20)",
          flush=True)


def live(program, data, seconds):
    pid = session(program, f"http://{HOST}:{PORT} -u ubnt", data)
    wait("Graphs: capacity")
    print("Live CPU (OKR-3):", flush=True)
    keys("g", "Enter")
    wait("Throughput RX", 20)
    cpu(pid, "graphs (reported only)", seconds)
    keys("q")
    wait("Device and link status")
    keys("t", "Enter")
    wait("airView: the spectrum")
    keys("e", "Enter")
    wait("Waterfall View: its last 24")
    keys("Enter")
    wait("Probability:", 20)
    cpu(pid, "airView, waveform", seconds)
    keys("q")
    wait("Waterfall View: its last 24")
    keys("2", "Enter")
    time.sleep(1)
    cpu(pid, "airView, waterfall", seconds)
    print(f"Memory (OKR-2): {memory_kb(pid) / 1024:.1f} MB at its peak in the session",
          flush=True)
    keys("q")


def alone(text):
    """What --only asks for."""
    words = text.split(",")
    if not set(words) <= set(ALONE):
        raise argparse.ArgumentTypeError(f"{text!r}: it takes {' and '.join(ALONE)}, with a comma")
    return words


def main():
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    p.add_argument("--program", default=f"{shlex.quote(sys.executable)} -m airos_tui",
                   help="the command that runs airos-tui (default: this folder's Python)")
    p.add_argument("--seconds", type=int, default=60, help="seconds on each live screen")
    p.add_argument("--only", type=alone, metavar="start,size",
                   help="measure only that, with no simulator and no screen")
    a = p.parse_args()
    words = shlex.split(a.program)
    first = shutil.which(words[0])
    if a.only:
        if not first:
            p.error(f"--only: {words[0]} is not there, or cannot be run")
        first = os.path.abspath(first)  # (start() runs it from the repository's folder)
        a.program = shlex.join([first, *words[1:]])
    binary = first and not os.path.basename(first).startswith("python")
    if a.only and "size" in a.only and not binary:
        p.error("--only size measures a binary: give it with --program")
    if binary and (not a.only or "size" in a.only):
        print(f"Size (OKR-4): {os.path.getsize(first) / 1e6:.1f} MB ({first})")
    if a.only:
        if "start" in a.only:
            start(a.program)
        return
    command = [*simulator(), "--airos", "8", "--port", str(PORT), "--mgmt-ip", HOST,
               "--restart", "1"]
    if answers():                       # (it would be the one measured)
        raise SystemExit(f"something already answers at {HOST}:{PORT} (a simulator left "
                         "running?): end it first")
    data = tempfile.mkdtemp(prefix="airos-bench-")
    sim = subprocess.Popen(command, cwd=REPO, stdout=subprocess.DEVNULL,
                           stderr=subprocess.DEVNULL)
    try:
        wait_simulator(sim)
        start(a.program)
        connection_screen(a.program, data)
        live(a.program, data, a.seconds)
    finally:
        tmux("kill-server")
        sim.terminate()
        sim.wait(timeout=10)
        end = time.time() + 10          # (the program writes recent.json as it ends)
        while any(os.path.exists(f"/proc/{pid}") for pid in PIDS) and time.time() < end:
            time.sleep(0.1)
        shutil.rmtree(data, ignore_errors=True)


if __name__ == "__main__":
    main()
