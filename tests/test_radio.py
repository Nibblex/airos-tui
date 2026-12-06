"""Tests of the radio on and off (device.radio): its wireless interface, WLAN0, turned off as
each web does it (airOS 8: Network → Interfaces → WLAN0 → Enabled, in its advanced
configuration mode; airOS 6: Network → Disable Network), what the status shows then, the
Wireless menu's row and applying it, against the simulator. All on 127.0.0.1."""
import sys
import threading

from _common import check, fails, FakeUI, suite  # noqa: E402
T, S, XDG = suite("radio")
tr = T.tr
B8, B6 = dict(S.BOARD[8]), dict(S.BOARD[6])
ADVANCED = "gui.network.advanced.status"


def sim_cfg(version, mode="bridge", **kw):
    """The simulator's configuration, with keys set (a__b = a.b) or deleted (None)."""
    c = T.Config(S.cfg_text(S.Device(version, "ubnt", "ubnt", 1, 60, mode=mode).running))
    for k, v in kw.items():
        if v is None:
            c.delete(k.replace("__", "."))
        else:
            c.set(k.replace("__", "."), v)
    return c


def after(c, flavor, on):
    return T._merge(c.copy(), T.plan_radio(c, flavor, on))


def untouched(c, plan):
    """None of the keys both firmwares refuse a configuration with (radio.status and
    radio.1.status disabled), nor the wireless page's."""
    return not [k for k in plan if k.startswith(("radio.", "wireless.", "aaa.", "wpasupplicant."))]


def unit_v8():
    print("=== airOS 8: Network → Interfaces → WLAN0 → Enabled (netconf.N.up) ===")
    c = sim_cfg(8)
    check("on, as its configuration has it (no netconf entry of ath0 with up disabled)",
          T.radio_on(c, "v8"))
    check("in the simple configuration mode, not offered: its web shows Interfaces only in the "
          "advanced one", T.radio_problem(c, "v8", B8) == tr(
              "Its web turns the radio on and off in Network → Interfaces → WLAN0, a section "
              "only its advanced network configuration shows. Switch to it first, here in "
              "Network → Configuration mode (the network does not change by switching)."))
    c.set(ADVANCED, "enabled")
    off = T.plan_radio(c, "v8", False)
    check("in the advanced one: off is up disabled on ath0's netconf entry, and nothing else",
          T.radio_problem(c, "v8", B8) is None and off == {"netconf.2.up": "disabled"}
          and untouched(c, off), str(off))
    c2 = after(c, "v8", False)
    check("  read back: off; and on again, up enabled", not T.radio_on(c2, "v8")
          and T.plan_radio(c2, "v8", True) == {"netconf.2.up": "enabled"}
          and T.radio_on(after(c2, "v8", True), "v8"))
    check("  an entry with up disabled counts even if the entry is disabled (its where())",
          not T.radio_on(sim_cfg(8, netconf__2__status="disabled", netconf__2__up="disabled"),
                         "v8"))
    mgmt = sim_cfg(8, gui__network__advanced__status="enabled", netconf__3__role=None,
                   netconf__2__role="mlan")
    check("not while the management is on WLAN0 (its toggle, disabled)",
          T.radio_problem(mgmt, "v8", B8) == tr("Its web does not let WLAN0 be disabled: the "
                                                 "management is on it."))
    router = sim_cfg(8, "router", gui__network__advanced__status="enabled")
    check("router mode: offered (there is no management interface)",
          T.radio_problem(router, "v8", B8) is None)
    bare = sim_cfg(8, gui__network__advanced__status="enabled")
    for k in [k for k in bare.keys() if k.startswith("netconf.2.")]:
        bare.delete(k)
    n = max(int(k.split(".")[1]) for k in bare.keys() if k.startswith("netconf.")
            and k.split(".")[1].isdigit()) + 1
    made = T.plan_radio(bare, "v8", False)
    check("without a netconf entry for ath0, one as its createNetconf makes it: status, "
          "devname, up, MTU 1500 and its automatic IP off",
          made == {f"netconf.{n}.status": "enabled", f"netconf.{n}.devname": "ath0",
                   f"netconf.{n}.up": "disabled", f"netconf.{n}.mtu": "1500",
                   f"netconf.{n}.autoip.status": "disabled"}, str(made))


def unit_v6():
    print("=== airOS 6: Network → Disable Network (every netconf entry's up) ===")
    c = sim_cfg(6)
    off = T.plan_radio(c, "v6", False)
    check("from «None» to WLAN0: only ath0's up changes (the rest already have it enabled)",
          T.radio_problem(c, "v6", B6) is None and off == {"netconf.2.up": "disabled"}
          and untouched(c, off), str(off))
    check("  and back to «None»", T.plan_radio(after(c, "v6", False), "v6", True)
          == {"netconf.2.up": "enabled"})
    c = sim_cfg(6, netconf__3__up=None)
    check("an entry without up gets it, as its page writes every entry's",
          T.plan_radio(c, "v6", False) == {"netconf.2.up": "disabled",
                                           "netconf.3.up": "enabled"})
    check("an entry with up disabled but itself disabled is not what its select shows",
          T.radio_on(sim_cfg(6, netconf__2__status="disabled", netconf__2__up="disabled"),
                     "v6"))
    lan0 = sim_cfg(6, netconf__1__up="disabled")
    check("LAN0 disabled: WLAN0 too is not one of its options (it would enable LAN0 again)",
          T.radio_problem(lan0, "v6", B6) == tr(
              "Its web («Disable Network», on its Network page) disables one interface, or "
              "LAN0 and LAN1 together (in SOHO mode, LAN1 and WLAN0): it does not offer WLAN0 "
              "off together with {others}, which is disabled now.", others="LAN0"))
    eth1 = {"netconf__9__status": "enabled", "netconf__9__devname": "eth1",
            "netconf__9__up": "disabled"}
    check("LAN1 disabled, not in SOHO mode: neither", T.radio_problem(
        sim_cfg(6, "router", **eth1), "v6", B6) is not None)
    soho = sim_cfg(6, "router", netmode="soho", **eth1)
    off = T.plan_radio(soho, "v6", False)
    check("in SOHO mode with LAN1 disabled: LAN1/WLAN0, one of its options",
          T.radio_problem(soho, "v6", B6) is None and off == {"netconf.2.up": "disabled"},
          str(off))
    check("  and on again, LAN1 alone stays", T.plan_radio(after(soho, "v6", False), "v6", True)
          == {"netconf.2.up": "enabled"})
    port = sim_cfg(6, netconf__2__up="disabled", bridge__1__port__2__status="disabled")
    on = T.plan_radio(port, "v6", True)
    check("bridge mode: enabled again, it gets its port of the bridge back (its canHavePort)",
          on == {"netconf.2.up": "enabled", "bridge.1.port.2.status": "enabled"}, str(on))
    taken = sim_cfg(6, netconf__2__up="disabled", bridge__1__port__2__status="disabled",
                    bridge__1__port__9__devname="ath0.10", bridge__1__port__9__status="enabled")
    check("  not if the bridge has one of its VLANs (ath0.10)",
          T.plan_radio(taken, "v6", True) == {"netconf.2.up": "enabled"})
    routed = sim_cfg(6, "router", netconf__2__up="disabled")
    for k in [k for k in routed.keys() if k.startswith("bridge.")]:
        routed.delete(k)
    routed.set("bridge.1.port.1.devname", "ath0")
    routed.set("bridge.1.port.1.status", "disabled")
    check("  nor in router mode", T.plan_radio(routed, "v6", True) == {"netconf.2.up":
                                                                         "enabled"})


def unit_status():
    print("=== the status: its wireless, disabled, as each web's main page shows it ===")
    st = {"host": {"hostname": "x"}, "wireless": {"essid": "North-Tower", "count": 1},
          "interfaces": [{"ifname": "eth0", "enabled": True},
                         {"ifname": "ath0", "enabled": False}]}
    for flavor in ("v8", "v6"):
        text = T.format_status(st, flavor)
        check(f"{flavor}: disabled, without its SSID", T.wlan_disabled(st)
              and tr("disabled: its wireless interface (WLAN0) is off") in text
              and "North-Tower" not in text, text)
    check("the short one, after applying", T.short_status(st)
          == tr("Wireless disabled: its wireless interface (WLAN0) is off."))
    check("without ath0 in status.cgi, or enabled: not disabled",
          not T.wlan_disabled({"interfaces": [{"ifname": "eth0", "enabled": False}]})
          and not T.wlan_disabled({"interfaces": [{"ifname": "ath0", "enabled": True}]}))


def start(version, port, **extra):
    srv = S.make_server(version, port, restart=0.3, test_secs=60)
    for k, v in extra.items():
        for c in (srv.dev.saved, srv.dev.system, srv.dev.running):
            c[k.replace("__", ".")] = v
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    dev = T.AirOS(f"http://127.0.0.1:{port}", "ubnt", "ubnt")
    dev.connect()
    ui = FakeUI()
    app = T.App(ui, dev, wait=1)
    app.load()
    return srv, srv.dev, dev, ui, app


def keys(app):
    return {k: b for k, _, b in app.changes()}


def row(ui):
    """The radio's row of the last Wireless menu."""
    return dict(ui.menus[-1][1]).get("o")


def flows(version, port):
    v = f"v{version}"
    print(f"=== {v}: the Wireless menu's row, applied against the simulator ===")
    extra = {ADVANCED.replace(".", "__"): "enabled"} if version == 8 else {}
    srv, d, dev, ui, app = start(version, port, **extra)
    try:
        ui.script = [("menu", "o"), ("yesno", 1), ("menu", None)]
        app.wireless_menu()
        asked = [t for k, _, t in ui.log if k == "yesno"]
        check(f"{v}: its row, first, and its question (No: nothing prepared)", not ui.script
              and ui.menus[0][1][0] == ("o", tr("Radio (WLAN0): {state}",
                                                state=tr("enabled")))
              and asked and asked[0].startswith(tr(
                  "Turn the radio off?\n\nIts wireless interface (WLAN0) goes down: the device "
                  "stops transmitting and its wireless link goes down, and with it the access "
                  "through it. Apply it with test mode: if you reach the device through that "
                  "link, it goes back by itself."))
              and (tr("Its web does it in Network → Interfaces → WLAN0 → Enabled.")
                   if version == 8 else tr("Its web does it in Network → Disable Network."))
              in asked[0] and not app.changes(), str(asked[:1]))
        ui.log.clear()
        ui.menus.clear()
        ui.script = [("menu", "o"), ("yesno", 0), ("menu", None)]
        app.wireless_menu()
        check(f"{v}: Yes: prepared, the row marked", not ui.script
              and keys(app) == {"netconf.2.up": "disabled"}
              and row(ui) == "* " + tr("Radio (WLAN0): {state}", state=tr("disabled")),
              str((keys(app), row(ui))))
        ui.log.clear()
        ui.script = [("yesno", 0), ("yesno", 0)]
        app.apply(test=True)
        asked = [t for k, _, t in ui.log if k == "yesno"]
        warning = tr("⚠ The radio turns off (its wireless interface, WLAN0): the device stops\n"
                     "  transmitting and its wireless link goes down. If you reach it through "
                     "that\n  link, you lose it: with test mode it comes back by itself; without "
                     "it, only\n  over the cable.")
        check(f"{v}: applying warns of it", asked and warning in asked[0], str(asked[:1]))
        st = dev.status()
        ath0 = next((i for i in st.get("interfaces") or [] if i.get("ifname") == "ath0"), {})
        check(f"{v}: tried and kept: saved, and its status.cgi says WLAN0 is off",
              d.saved.get("netconf.2.up") == "disabled" and not app.changes()
              and ath0.get("enabled") is False and T.wlan_disabled(st)
              and (st["wireless"].get("count") == 0), str((d.saved.get("netconf.2.up"), ath0)))
        ui.log.clear()
        ui.script = [("menu", "o"), ("yesno", 0), ("menu", None)]
        app.wireless_menu()
        ui.script = [("yesno", 0), ("yesno", 0)]
        app.apply(test=True)
        check(f"{v}: on again", d.saved.get("netconf.2.up") == "enabled"
              and not T.wlan_disabled(dev.status()))
    finally:
        srv.shutdown()
        srv.server_close()


def simple_mode(port):
    print("=== airOS 8 in the simple configuration mode: the row says where its web does it ===")
    srv, d, dev, ui, app = start(8, port)
    try:
        ui.script = [("menu", "o"), ("menu", None)]
        app.wireless_menu()
        notes = [t for k, ti, t in ui.log if k == "msgbox" and ti == tr("Radio")]
        check("a message, and nothing prepared", not ui.script and not app.changes()
              and notes == [T.radio_problem(app.working, "v8", app._board())], str(notes))
    finally:
        srv.shutdown()
        srv.server_close()


def rebuilt(port):
    print("=== changing the network mode turns it on: said with what is lost ===")
    srv, d, dev, ui, app = start(6, port, netconf__2__up="disabled")
    try:
        ui.script = [("menu", "m"), ("menu", "router"), ("yesno", 1), ("menu", None)]
        app.network_menu()
        asked = [t for k, _, t in ui.log if k == "yesno"]
        check("its question lists the radio off among what is lost", not ui.script and asked
              and tr("the radio off (WLAN0 turns on again)") in asked[0], str(asked[:1]))
        summary = app.network_summary()
        check("the network summary marks its interface off",
              tr("(off: its interface is down)") in summary, summary)
    finally:
        srv.shutdown()
        srv.server_close()


unit_v8()
unit_v6()
unit_status()
flows(8, 18301)
flows(6, 18302)
simple_mode(18303)
rebuilt(18304)
print("FAILURES:", fails if fails else "none")
sys.exit(1 if fails else 0)
