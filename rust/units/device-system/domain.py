"""The inputs that `rust-anything record`, and gate's held-out step with another seed, give to
device-system's exports (AD-36): boards of each generation, configurations, dates, backups, names
and passwords, with odd values and non-ASCII texts. A configuration is a plain dict of texts, never
a Config, and every name, address and password is made up.

rust-anything.json names this script as the unit's domain, from the repository's root, and
rust-anything sets RUST_ANYTHING_SEED and RUST_ANYTHING_CASES (the calls of each function). After a
change here, record again, with the Data folder in a scratch folder; it keeps the `--messages` of
the first time:

    XDG_DATA_HOME=$(mktemp -d) sh rust/unit.sh device-system record

No number goes beyond 64 bits, where the port differs, as docs/design.md says."""
import json
import os
import random

rnd = random.Random(int(os.environ.get("RUST_ANYTHING_SEED", "0")))
CASES = int(os.environ.get("RUST_ANYTHING_CASES", "200"))


def pick(*options):
    return rnd.choice(options)


def some(options, share=.7):
    """A dict of some of `options`, each a key and what draws its value, in any order."""
    items = [(key, draw()) for key, draw in options.items() if rnd.random() < share]
    rnd.shuffle(items)
    return dict(items)


def text(letters, low, high):
    return "".join(rnd.choice(letters) for _ in range(rnd.randrange(low, high + 1)))


def switch():
    return pick("enabled", "enabled", "disabled", "true", "false", "1", "0", "", "Enabled", "01")


def flavor():
    return pick("v8", "v8", "v6", None)


def flag():
    return pick("1", "1", "1", "0", "", "2", " 1", "1x", "01", "0x1", "x", "+1", "١")


def mac():
    """A made-up MAC address, of those that no maker has (the second bit of its first byte)."""
    return ":".join(["02"] + [f"{rnd.randrange(256):02X}" for _ in range(5)])


def model():
    return pick("Made-up 5AC", "Antena ñ", "", "M5", " ")


def radios():
    """The keys of a board's radios: which of them its web leaves out."""
    out = {}
    for _ in range(rnd.randrange(4)):
        n = pick("1", "2", "2", "3", "0", "03", "٢", "x", "11")
        last = pick("web_exclude", "web_exclude", "web_exclude", "chanbw", "web_exclude.x")
        out[f"{pick('radio', 'radio', 'radio', 'xradio')}.{n}.{last}"] = pick("1", "1", "0", "")
    return out


def board():
    out = {**some({
        "board.name": model, "board.hwaddr": lambda: pick(mac(), mac(), mac().lower(), "", "ñ:'/"),
        "board.reboot": lambda: pick("30", str(rnd.randrange(200)), "", "x", " 45 ", "-5", "٣٠"),
        "feature.g3": lambda: pick("0", "0", flag()), "feature.g2": flag, "feature.gps": flag,
        "feature.ext_reset": flag, "feature.poe_passthrough": flag}), **radios()}
    return out


def name():
    """A user's name, or a device's: near the limits of their lengths, and with odd characters."""
    words = pick("tower", "Torre 9", "ñandú", "a.b-c_d", "-x", ".x", "_x", "9", "ro", "admin",
                 "tower\n")
    long = text(pick("ab", "aé", "a𝕏", "😀"), 1, 1) * pick(15, 16, 30, 31, 32, 33, 63, 64, 65, 80)
    return pick(words, words, words, "", " ", "\u3000", long, long, text("aZ9_.- ñ", 1, 6))


LETTERS = "abcxyzABCXYZ"


def password():
    """A new password: short, long, repetitive, or with what each check looks for."""
    alphabet = pick(LETTERS + "0123456789", LETTERS + "0189!@#_-$ñÑ", "aB3!", LETTERS + "09!~😀𝕏",
                    "0123456789", LETTERS, "abñİßσΣ")
    size = pick((1, 11), (12, 12), (12, 19), (12, 19), (12, 19), (20, 63), (60, 70))
    made = text(alphabet, *size)
    if rnd.random() < .45:
        at = rnd.randrange(len(made) + 1)
        piece = pick("aaa", "...", "😀😀😀", "\n\n\n", "11", "\u2028", "\n", "\r", "Ubnt", "ubnt",
                     "PASSWORD", "password", "ñññ", "abcabcabc", "a1!a1!", "Tower")
        made = made[:at] + piece + made[at:]
    return made


def strong():
    """A password that airOS 6's page may take, or not for one thing."""
    made = [text(LETTERS[:6], 1, 5), text(LETTERS[6:], 1, 5), text("0123456789", 1, 5),
            text("!@#-_.ñ", 1, 5), text("aB3!", 0, 9)]
    rnd.shuffle(made)
    return "".join(made) + pick("", "", "", "\u2029", "\n", "😀", "aB3!aB3!aB3!")


def weak():
    """A password with each kind of character that airOS 6's page scores low: a piece again and
    again, and a symbol that it does not count, or only `_`."""
    piece = text(pick("a", "ab", "aB1"), 1, 4)
    return (piece * 24)[:pick(9, 10, 12, 16, 24)] + pick("B1-", "B1_", "B1.", "1-B", "zB1ñ")


def username():
    return pick("tower", "Tower", "", "ubnt", "ñandú", "Σσς", "İ", "a")


def pair():
    """A password and the user's name, which may hold each other."""
    new = pick(password, strong, strong, weak, weak)()
    return [new, pick(username(), username(), new, new.swapcase(), new[2:7], new + "x",
                      "x" + new.upper())]


def zone():
    return pick("UTC", "ART3", "ART3", "CET-1CEST,M3.5.0,M10.5.0/3", "WET0WEST,M3.5.0/1,M10.5.0",
                "GMT0BST,M3.5.0/1,M10.5.0", "GMT+12", "NPT-5:45", "XYZ-3", "(x)y", "(", "(a\nb)c",
                "", "ñ")


def date():
    """A date as the web's calendar writes it, as people do, or none."""
    year = pick(str(rnd.randrange(1990, 2040)), "2024", "2023", "1900", "2000", "0999", "0000",
                "99", "٢٠٢٤")
    month, day = str(rnd.randrange(0, 14)), str(rnd.randrange(0, 33))
    if rnd.random() < .3:
        month, day = "2", pick("28", "29", "30")
    if rnd.random() < .5:
        month, day = month.zfill(2), day.zfill(2)
    day = pick(day, day, day, day.rjust(2), "1٢", "٢1")
    made = pick(f"{month}/{day}/{year}", f"{month}/{day}/{year}", f"{year}-{month}-{day}")
    return pick("", " ", "\n") + made + pick("", "", "", " ", "\n", "0", "x")


def stamp():
    day = f"{rnd.randrange(1, 13):02d}{rnd.randrange(1, 29):02d}"
    return pick(f"20{rnd.randrange(10, 40)}{day}0000",
                "202401020000", "202413450000", "202401020000\n", "20240102", "2024010200000", "",
                "٢٠٢٤01020000")


def settings():
    """What the date's form gives."""
    out = {"zone": zone(), "startup": pick(True, False), "date": pick(date(), date(), date(), ""),
           "ntp": pick(True, False), "server": pick("ntp.example", "", "ñ")}
    if rnd.random() < .04:
        del out[pick(*out)]
    return out


def language():
    return pick("es_ES", "pt_PT", "en_US", "ñ", "xx")


def languages():
    names = {"code": language, "lang": lambda: pick("Español", "Português", "", "English")}
    return [some(names, .85) for _ in range(rnd.randrange(5))]


SWITCHES = ("system.external.reset", "airview.status", "system.poe_passthrough",
            "system.autosend_crash_reports", "system.leds.nightmode")


def number():
    whole = str(rnd.randrange(-200, 200))
    return pick(whole, whole, f"{whole}.{rnd.randrange(1000)}", "90", "-90", "90.0001", "180",
                "-180.5", "10000", "10000.1", "-0", "0", "", " ", " 12.5 ", "1,000", "+5", "1.",
                ".5", "1e3", "x", "٩", "12.5\n", "\x1c12", str(rnd.randrange(12000)))


def config():
    """The keys that the System page reads."""
    return some({
        "resolv.host.1.name": lambda: pick("Torre ñ", "tower", "", "Made-up 5AC"),
        "system.timezone": zone, "system.date.status": switch, "system.date.timestamp": stamp,
        "ntpclient.status": switch, "ntpclient.1.server": lambda: pick("ntp.example", "", "ñ"),
        "gui.language": lambda: pick("", language()), **{key: switch for key in SWITCHES},
        "radio.1.ff_cap_rep": lambda: pick("0", "1", "1", "2", "", "x", " 1", "0x1", "-1", "1.9"),
        "system.airosx.prov.status": switch,
        "users.1.name": lambda: pick("tower", "ñandú", "", "ubnt"), "users.2.status": switch,
        "users.2.name": lambda: pick("ro", "", "tower"),
        "users.2.password": lambda: pick("made-up", "", "-"), "system.latitude": number,
        "system.longitude": number, "system.height": number})


def account():
    """The accounts, as `accounts` gives them, with what the form changed."""
    out = {"admin": pick("tower", "ro", name()), "ro": pick(True, True, False),
           "ro_name": pick("ro", "tower", "", name()), "ro_password": pick(True, True, False)}
    if rnd.random() < .04:
        del out[pick(*out)]
    return out


def user():
    return pick("tower", "tower", "ro", "ro", name(), name(), name())


def status():
    """What status.cgi says of the Management Radio."""
    if rnd.random() < .15:
        return pick({}, {"provmode": None}, {"provmode": "x"}, {"provmode": []}, {"provmode": {}})
    value = {"status": lambda: pick(-1, 0, 1, 2, "-1", "1", None, "x", 1.0, True),
             "timeout": lambda: pick(0, 60, 899, "30", None, "", "x", 12.7)}
    return {"provmode": some(value, .85)}


def state():
    """What tdd_reporting_offered and tdd_reporting_editable read of a status."""
    return some({"ap": lambda: pick(True, True, True, False, None, 1),
                 "ptp": lambda: pick(True, False, False, None),
                 "tdd_duration": lambda: pick(0, 5, 8, 10, None, "5")}, .85)


def cfg_text():
    """The text of a configuration, as its web takes one or with too few lines."""
    keys = ["radio.1.mode=master", "netconf.1.ip=192.0.2.9", "wireless.1.ssid=made-up ñ"]
    lines = [f"made.{n}.up={text('ab ñ', 0, 4)}" for n in range(pick(0, 7, 8, 9, 10, 12))]
    lines += rnd.sample(keys, pick(0, 1, 2, 3, 3))
    masked = pick("-", "-", "made-up", "", " -")
    for _ in range(pick(0, 1, 1, 2)):
        users, n = pick("users", "users", "users", "xusers"), pick("1", "2", "٣", "x")
        lines.append(f"{users}.{n}.password={masked}")
    lines += pick([], [], ["# made up"], ["no equal sign"], [""])
    rnd.shuffle(lines)
    return pick("\n", "\n", "\n", "\r\n", "\u2028").join(lines) + pick("", "\n")


def backup():
    """A backup file: the parts that cfg.cgi puts before the configuration, or none."""
    parts = [pick(cfg_text(), cfg_text(), "made up", "") for _ in range(pick(1, 1, 2, 2, 3))]
    out = parts[0]
    for part in parts[1:]:
        mark = pick("### PART ###", "### PART SHA512 ###", "### PART###", "### PART ### ",
                    "## PART ##", "x### PART ###")
        out += pick("", "\n", "\n") + mark + pick("\n", "\n", "\r\n", "") + part
    return out


def full_version():
    return pick(f"WA.made.v8.7.{rnd.randrange(30)}", "XW.v6.3.6", "", ".", "ñ.v8", "W A", "2WA")


def named():
    """A device's new name. On airOS 6, only one that its web takes: the message of its rule is
    core-validation's, which gate's `literals` reads too and system.py does not spell.
    tests/system.rs compares the names that it does not take."""
    new, web = name(), flavor()
    while web != "v8" and not (1 <= len(new) <= 64 and new.isascii() and new.isprintable()):
        new = name()
    return [new, web]


def renamed():
    """A device's new name, or its model's, with its board."""
    of = board()
    return [pick(name(), of.get("board.name") or ""), flavor(), of]


def changed():
    """A new password, alone or with the current one, and its field's length. Not one with a word
    that its web refuses, whose message only tests/system.rs compares: system.py writes three
    messages of these functions in two pieces, and gate's `literals`, which takes each for a
    recorded value that system.py does not spell, passes with two."""
    new = pick(password(), password(), password(), "")
    while any(word in new.lower() for word in ("ubnt", "password")):
        new = password()
    more = pick([], [], [pick(new, "made-up")], ["made-up", pick(8, 16, 31, 64, 200)])
    return [new, *more]


CALLS = {
    "device_name": lambda: [config(), flavor(), board()],
    "device_name_problem": named,
    "device_name_updates": renamed,
    "time_zones": lambda: [board()],
    "zone_label": lambda: [zone(), board()],
    "zone_short": lambda: [zone(), board()],
    "date_settings": lambda: [config()],
    "startup_date": lambda: [date()],
    "date_problem": lambda: [pick("server", "date"),
                             pick(date(), date(), "", " ", "ntp.example", None, 5)],
    "plan_date": lambda: [settings()],
    "reset_wait": lambda: [board()],
    "support_filename": lambda: [full_version(), board()],
    "backup_filename": lambda: [full_version(), board()],
    "backup_config_part": lambda: [backup()],
    "backup_kind": lambda: [backup()],
    "password_problem": changed,
    "airview_offered": lambda: [board()],
    "device_switches": lambda: [board()],
    "switch_on": lambda: [config(), pick(*SWITCHES, *SWITCHES, *SWITCHES, "ñ")],
    "ui_language": lambda: [config()],
    "language_name": lambda: [language(), languages()],
    "tdd_reporting_offered": lambda: [state(), board()],
    "tdd_reporting_editable": lambda: [state()],
    "tdd_reporting": lambda: [config()],
    "management_radio_offered": lambda: [board()],
    "provmode_startup": lambda: [config()],
    "provmode_state": lambda: [status()],
    "management_radio_up": lambda: [status()],
    "accounts": lambda: [config()],
    "v6_password_verdict": pair,
    "v6_password_problem": pair,
    "v6_username_problem": lambda: [name()],
    "setup_username_problem": lambda: [name()],
    "admin_name_problem": lambda: [user(), account()],
    "ro_name_problem": lambda: [user(), account()],
    "plan_accounts": lambda: [account()],
    "ro_password_problem": lambda: [pick(password(), password(), "", name())],
    "location_offered": lambda: [board()],
    "location": lambda: [config()],
    "location_problem": lambda: [pick("lat", "lat", "lon", "lon", "height", "height", "x"),
                                 pick(number(), number(), number(), None, 12, -95.5)],
    "plan_location": lambda: [{field: number() for field in ("lat", "lon", "height")
                               if rnd.random() < .98}],
    "imperial": lambda: [pick(840, 826, 724, 0, None, rnd.randrange(900))],
    "height_shown": lambda: [number(), pick(True, True, False)],
    "height_saved": lambda: [number(), pick(True, True, False)],
}

# A day that does not exist, and each format with no zeros or with them: at every seed.
for day in ("02/29/2023", "1/2/2026", "2026-01-02"):
    form = {"zone": "UTC", "startup": True, "date": day, "ntp": True, "server": "ntp.example"}
    for function, arguments in (("startup_date", [day]), ("date_problem", ["date", day]),
                                ("plan_date", [form])):
        print(json.dumps({"fn": function, "args": arguments}, ensure_ascii=False))
for function, arguments in CALLS.items():
    for _ in range(CASES):
        print(json.dumps({"fn": function, "args": arguments()}, ensure_ascii=False))
