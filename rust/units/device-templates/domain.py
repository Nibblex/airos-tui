"""The inputs that `rust-anything record`, and gate's held-out step with another seed, give to
device-templates' exports: both webs with their four modes, every pair of them at each seed, and
webs and modes that no firmware has, whose answer is a `KeyError`.

rust-anything.json names this script as the unit's domain, from the repository's root, and
rust-anything sets RUST_ANYTHING_SEED and RUST_ANYTHING_CASES (the calls of each function). After a
change here, record again, with the Data folder in a scratch folder; it keeps the `--messages` of
the first time:

    XDG_DATA_HOME=$(mktemp -d) sh rust/unit.sh device-templates record"""
import json
import os
import random

rnd = random.Random(int(os.environ.get("RUST_ANYTHING_SEED", "0")))
CASES = int(os.environ.get("RUST_ANYTHING_CASES", "200"))
WEBS = ("v6", "v8")
MODES = ("bridge", "router_no_bridge", "router_with_bridge", "soho")


def made_up():
    """A name made at random, or one near to a right one."""
    made = "".join(rnd.choice("bdgirsv68_ñ'\"\\ \n") for _ in range(rnd.randrange(9)))
    return rnd.choice((made, made, "V8", "v7", "router", "Bridge", "soho "))


def web():
    return rnd.choice((*WEBS, *WEBS, made_up()))


def mode():
    return rnd.choice((*MODES, made_up()))


calls = [("mode_sections", [w]) for w in WEBS]
calls += [("mode_sections", [web()]) for _ in range(CASES - len(calls))]
pairs = [("mode_template", [w, m]) for w in WEBS for m in MODES]
calls += pairs + [("mode_template", [web(), mode()]) for _ in range(CASES - len(pairs))]
for function, arguments in calls:
    print(json.dumps({"fn": function, "args": arguments}, ensure_ascii=False))
