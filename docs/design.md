# Design

How airos-tui mirrors the web of an airOS 8 or airOS 6 antenna: the same pages, the same validations and the same steps. It uses no SSH and installs nothing on the device.

## The web's addresses

It uses the same addresses as the device's own web interface, so it needs no SSH; these:

  airOS 8 (AC series): /api/auth, /api/info/public, /poll.cgi, /status.cgi, /getcfg.cgi,
                       /writecfg.cgi, /test_mode.cgi, /apply.cgi, /discard.cgi, /reboot.cgi,
                       /reset.cgi, /pwd.cgi, /support.cgi, /cfg.cgi, /cfgupl.cgi, /fwupl.cgi,
                       /fwflash.cgi, /api/fw/*, /api/warnings, /api/warnings/dismiss,
                       /api/unms/*, /api/regdomain, /api/regdomain/country, /api/pppoe/info,
                       /api/pppoe/restart, /api/provmode, /stakick.cgi, /survey.json.cgi,
                       /discovery.cgi, /pingtest_action.cgi, /api/traceroute,
                       /sptest_action.cgi, /ipscan.cgi, /api/firewall/user-rules,
                       /api/firewall/port-forward, /api/dhcp-server/leases, /airviewdata.cgi
  airOS 6 (M series):  /login.cgi, /index.cgi, /poll.cgi, /status.cgi, /cfg.cgi,
                       /getboardinfo.sh, /system.cgi (config upload), /apply.cgi,
                       /discard.cgi, /reboot.cgi, /regdomain_by_country.cgi, /cc_change.cgi,
                       /pppinfo.cgi

## Test mode and safe writes

Changes can be applied in "test mode": the device uses them without saving them and, if
you do not confirm them in time (for example because you lost the connection), it goes
back to the previous configuration by itself.

Like the web, it sends the whole configuration, so before sending it reads the device's
again: if it is not the one read (changed meanwhile in its web or in another session, or a
test that went back by itself), it says which keys changed and, if you accept, prepares your
pending changes again on top of it. If the device's configuration repeats a key with
different values (an edit by hand, a script), it reads the one its web shows, but warns: the
device may be using another (it reorders those lines itself when it applies them), and what
is applied then keeps only the one shown, written once (its web says nothing). While a test
is in progress on the device it sends nothing, nor what the device saves at once (the
country, UISP, the passwords), until that test is kept or reverted. If something goes wrong
in the program itself, it says so and what was prepared stays pending (the details go to
last-error.txt in its data folder, readable only by you).

## Network

The "Network" section changes the network mode (bridge, router or SOHO) the way the web does:
it drops the network and loads the new mode's defaults (the firmware templates), with the
adjustments the web makes when saving, and keeps the IP you are connected through on the side
your PC is on (to bridge mode it proposes the template's IP, as the web's form does, and asks
whether it is static or from DHCP). It also switches the management IP (bridge) or the WAN
(router/SOHO) between static, DHCP and PPPoE (WAN only, as in the web), gateway, DNS, fallback
IP, automatic IP, STP, NAT, blocking management from the WAN, and the LAN with its DHCP
server, touching the same keys as the web. With PPPoE it also shows the session status and
reconnects it, and in test mode it tells you whether it connected before you decide. If you
change the IP you are connected through, it reconnects to the new one by itself, checking by
its MAC that what answers is the same device, with Ubiquiti discovery or with the session it
has, never giving your user and password to whatever answers there (or it looks the device up
by MAC with Ubiquiti discovery, and at its fallback IP, if it moves to DHCP or PPPoE). However
a test ends (kept, reverted, or its time running out just as it is being decided), it then
points where the device answers: at the new address, web and administrator, or at the previous
ones.

On airOS 8 in bridge mode the "Network" section also has the web's Management VLAN (with the
simple network configuration, as its web): the management, with its address, goes to a VLAN
of every port (a VLAN on each hardware interface, the bridge br1 with them and the
management there, and the ebtables entries with which br0 leaves that VLAN's traffic to
them) and back, written as its web writes it, and prepared as the rest: it is applied with
test mode, which brings the device back if the computer is not on that VLAN.

On airOS 8 the "Network" section also has what its web shows of each mode: in router and
SOHO modes the LAN screen (its address; its DHCP server, disabled, enabled with its range,
netmask, lease time and DNS servers, or relaying to another server; the DNS proxy; and the
leases the device gave) and port forwarding; with the advanced network configuration, the
firewall (IPv4 and IPv6, in any mode: ebtables in bridge mode, iptables and ip6tables in
router mode, in order, moving its rules up and down, and the rules the device has in use)
and, in router mode, the DHCP reservations. Each one is read and written as its web does,
with its checks and messages, and prepared as the rest. It also switches the web's
configuration mode (airOS 8): to advanced, only the mode; back to simple, the mode when the
network fits it and, when it does not (VLANs, bridges, IP aliases, firewall or traffic
shaping rules), the network built again from its mode's template, as its web does after
asking, but keeping the address of the management or the WAN (static, DHCP or PPPoE; its
web keeps only a static one) and, in router and SOHO modes, its NAT, management blocking,
DMZ, cloned MAC and LAN with its DHCP server (which its web resets). Switching back to the
mode the device has also offers to bring back its network as the device has it (its web
keeps the rebuilt one). In advanced mode it has the web's
VLANs (on a hardware interface; on an access point a wireless one gets a bridge of its own)
and bridges (their ports, STP and, in bridge mode, DHCP option 82): each with its netconf
entry, and, when one goes away or is disabled, its firewall and traffic shaping rules too.

## Services

The "Services" section turns Ubiquiti discovery and CDP on or off with the same keys as the
web's Services page and, like the web, updates the management ports the DMZ keeps for the
device (UDP 10001 only while discovery is on). On airOS 8.6 and later it also turns LLDP on
or off: the web does not show it, so it sets the key the firmware reads
(discovery.lldp.status; on when it is missing). On airOS 8 it also has the rest of that
page, with the web's defaults, rules and messages, prepared as the other changes: the ping
watchdog (the address to ping, how often, the startup delay, the failures before it reboots
the device and saving the support info first), the SNMP agent (community, contact and
location), the web server (HTTPS and both ports: after applying, the program reconnects at
its new address, and test mode brings it back if it cannot), the SSH server (its port,
password authentication and the authorized keys, imported from a public key file or pasted),
the Telnet server and the system log (also sent to a remote server); changing the web
server, SSH, Telnet or SNMP updates the DMZ's management ports too. A server's port must
not be one of the system's or another server's, as in the web, nor a range (which the web
lets through, leaving the server down), and it is saved as the number the web reads. Gen3
boards get what their web has (no discovery, CDP, SNMP or Telnet). And UISP, as the switch
in its web's header: management on or off and its key, sent at once (/api/unms/enable or
disable) and saved by the device, without test mode, with the connection status. As its
web, when the program starts it shows the notice the device has of a reboot by the ping
watchdog, a flash memory failure or an unexpected reboot, with "Download Support Info" and
"Dismiss" (the crash report the web offers to send to Ubiquiti is not sent).

## Wireless

The "Wireless" section has the settings of the web's Wireless page and its advanced ones:
the wireless mode (access point or station; PtP or PtMP on airOS 8, WDS on airOS 6), the
SSID and hiding it, locking a station to an AP MAC, the country, channel width, frequency
and frequency list, antenna and cable loss, the EIRP calculation, power and distance, the
airMAX frame (airOS 8), the security (none, WPA2 with a key, WPA2 enterprise with RADIUS or
with a user), the MAC access list, the station's backup SSID (airOS 8), airMAX (airOS 6)
and the advanced settings. It reads and saves the page the way each web does (airOS 8: its
models; airOS 6: link.cgi, advanced.cgi, ubnt.cgi and macacl.cgi) and writes only the keys
the change brings, with the values the web gives them: for example, turning an access point
into a station also moves the security to the station's keys and, on a bridge, sets the
ARP-NAT and EAPOL rules. The quick settings for the SSID, the WPA2 key and the power go the
same way. On airOS 8 the country changes as in its web (POST /api/regdomain/country): right
away and saved, without test mode; then what the new country does not allow (frequency,
power…) is prepared as the other changes. airOS 8 Gen3 boards (60 GHz) are left out.

Its first row turns the radio on or off as each web does: neither has a switch for the radio
itself (both refuse a configuration with radio.status or radio.1.status disabled), so both
turn its wireless interface, WLAN0 (ath0), down with netconf.N.up. On airOS 8 it is
Network → Interfaces → WLAN0 → Enabled, a section only its advanced configuration mode
shows, so in the simple mode the row says so instead; and, as there, not while the
management is on WLAN0. Without a netconf entry for ath0 it makes one as its web does
(status, devname, up, MTU 1500, its automatic IP off), at the next free number where its web
would take the count of entries plus one (which, past a gap, is one in use). On airOS 6 it is
Network → "Disable Network" (none, one interface, LAN0 and LAN1, or in SOHO mode LAN1 and
WLAN0): every netconf entry gets its up, and one enabled again in bridge mode gets its port of
the first bridge back; with another interface already disabled, the row only offers what that
select can choose. Applying warns that the wireless link goes down (with test mode it comes
back); the status shows the wireless as disabled, as both main pages do, and changing the
network mode says that it turns on again (its template has it on).

## Stations, graphs and the status screen

"Stations" is the stations table of the web's main page (airOS 8): each one's data, with
the throughput of two reads, kicking one or all (POST /stakick.cgi) and, on a station,
reconnecting to its access point, as the "Reconnect" of that page. "Graphs" are that page's
graphs, live: the capacity, throughput and latency of this device and of the other end (on
an access point with several stations, the one chosen), kept as its web keeps them (a read
of status.cgi every second, its last 120 points) and drawn with text. The status screen
shows that page's distance warning (in PtMP with "Flexible (legacy)" framing, near the limit
of the channel width), the distance between both ends when they have coordinates (their GPS,
or the Location of the System page) and, on boards with GPS, its GPS group of both ends.

## Tools

"Tools" has the web's network tools (airOS 8), run by the device as its web runs them: the
ping (one request per packet, live, with its table and results), the traceroute (hop by hop,
up to 30) and the speed test against another device (with its user and password, which are
kept only in memory and only if asked; any key stops it). It also has the antenna alignment
(the signal of each end and chain, refreshed every second, with the best one seen and its
warnings) and site survey (the access points around; on a station, choosing one prepares its
SSID, its MAC, the PtP or PtMP mode and the security it announces, as the Wireless page
does). First in Tools, where the board has it (airOS 8), airView: the spectrum the device
hears, read as its web's airView dialog reads it (/airviewdata.cgi every 800 ms, or 400 ms
when nothing was new) and computed as its web computes it, in its three views, live and in
text: the waveform (how often each power is heard at each frequency, its ten bands as five
characters, and the power of the moment), the waterfall (its last 24 reads) and the ambient
noise level (each minute's peak or each hour's average, with its time axis), all with its
frequency axis and its legends; with its messages when it is disabled or the management
radio has it.

## System

"System" has the settings of the web's System page: the firmware update (airOS 8, as its web:
"Check for Updates", "Check Now" and the download it offers with its license, uploading a
firmware file, and the notice to update or discard it, which is also asked when the program
starts and one is waiting; with "Check for Updates" on it checks once a day as it starts; after
updating it waits until the device has restarted, since what answers before is the old firmware
still writing the new one; for a device without internet it also checks from this computer,
through its internet: it asks Ubiquiti's update server what the device would ask, downloads the
firmware here, asking first and saying its size (kept in firmware/ in its data folder, for other
devices too, where Upload Firmware looks first), checks it against the md5 the server gives,
shows its license and uploads it as Upload Firmware does), the device name (on airOS 8 as its
web: 1 to 64 characters of any kind, and the model's own name is saved empty), the rest of its
Device section (airOS 8: the language of its web, from the list the device gives, and the
switches its board has: external reset, airView, PoE passthrough, sending crash reports and the
LEDs night mode; on an access point, the TDD capacity reporting), the Management Radio of Gen2
and Gen3 boards (whether it starts with the device, and its button, which turns it on for 15
minutes or off right away, as the web: /api/provmode), the date settings (airOS 8, as its web:
the time zone from its list, the startup date and the NTP client with its server; the status
screen then says whether the date is synchronized), the System Accounts (airOS 8: the
administrator's name, which the program follows after applying it, as test mode does when it
goes back; the administrator password, as the web's dialog: checked by the device, applied and
saved right away; and the read-only account, with its name and its password, which the device
saves right away, as with its web, turning the account on), the Location (airOS 8, without GPS:
latitude, longitude and height, in feet where its web uses them) and its Device Maintenance:
rebooting (what is not applied yet stays pending), the reset to factory defaults and the support
file (airOS 8, as the web: the reset is asked once and ends the session, after saving a backup;
the support file is saved with the name the web gives it) and the backups of the configuration.
On airOS 8 they are the web's: the device's own file (cfg.cgi, with the password hashes) saved
with its name, and uploading one (cfgupl.cgi) to apply it, without test mode and following the
device if it moves (its address, its web or its administrator), or to discard it, which is also
asked when the program starts and the device has one waiting. airos-tui's older backups (without
the passwords) and those of airOS 6 are loaded as pending changes, keeping the device's
passwords. Before applying changes or resetting, a backup is saved in the backups folder (on
airOS 8, the device's own file; if it cannot be written, it asks whether to go on without it).

## Discovery

Discovery (finding the antennas) needs no user or password: it uses Ubiquiti discovery (the
query of its official tool, UDP 10001), which every antenna answers with its name, model,
firmware, mode, SSID, uptime and addresses. It asks on every network interface of this computer
(not only the one with the default route), on each of its IPv4 networks if it has several
addresses, or a specific IP, which works across routers, or a range in CIDR notation
(10.3.0.0/24): one of this computer's networks with its broadcast, any other address by address
(up to a /22). Leave the IP empty on the connection screen, open it in Tools while connected to
a device (it marks that one), or use --discover without opening the interface (table or
--json). --discover also listens for the CDP and LLDP announcements the antennas of your own
link send by themselves (about once a minute; it needs root), and says which protocols found
each device. With --active-scan (or its option on the screen) it also finds those that do not
announce themselves (discovery, CDP and LLDP off): it asks each address of your networks, or of
a range, for its web, with no user or password (airOS 8 tells its model at /api/info/public,
and whether it waits for its first setup or keeps the factory password; airOS 6, its MAC in its
session cookie), and on your networks ARP gives their MAC. Only airOS antennas are listed (not
other devices that answer discovery, CDP or LLDP, nor other webs). Tools also has the web's
Device Discovery (airOS 8): the antenna itself asks on its networks (/discovery.cgi, as its
web: 0.5, 1 and 5 seconds) and lists what it finds with the columns of its web. From either
list, connecting to another device leaves the one connected, as exiting does, once this
computer reaches its web.

Three situations of this computer and its network:

- Several addresses (a second one, to reach an antenna with factory settings): both searches
  cover the network of each address, but for those of 127.0.0.0/8. Ubiquiti discovery sends each
  query once through each network of each interface, from this computer's first address there;
  with one of those networks as the target, only there. The active search asks each address of
  them once, never this computer's own, and leaves out the networks over a /22 (it says so) and
  those of a /31 or a /32.
- No IPv4 address (a cable with no DHCP): the program says so instead of the usual causes of no
  answer, which would blame the antenna, another network or a firewall: --discover on standard
  error, before it searches, and the screen in its list and in its active search, which then ask
  nothing. --discover still listens for CDP and LLDP, which need no address. A target in
  127.0.0.0/8 is searched as always. Where the addresses cannot be read (a system that is not
  Linux), it searches with a plain broadcast, without saying that there is none.
- A web that never ends its answer: each read waits 8 s at most, and a whole request of the
  active search, 15 s since its connection opened (an antenna with a slow TLS needs a few). Past
  that it is as one that did not answer in time: asked again in the second round, and then given
  up, so one web cannot hold the search.

What a device says of itself (its name, model, SSID, firmware and port) comes with no login,
and --discover writes it on the terminal: each control character in it becomes a space, so that
no device of the network can clear the list or change its rows. So does each character with no width
of its own, such as those that turn the text around, with which a name could pass for another. In
debug.log each control character but the tab is a space too.

## Validations

Before sending anything it validates the values with the same data the web uses: the hardware
power range (board.info), the legal limit for the country, the channel, the antenna and the
cable (the country table the device itself provides), the allowed frequencies and channel
widths, netmasks, ports and the type of every key. A power above the legal limit is refused,
as both webs refuse it, and goes down to it by itself where the web lowers it (airOS 6
whenever its page works the limit out again; both when the device already has it above).

## Languages

The interface speaks English and Spanish: --lang, or AIROS_LANG, or the system locale
(LC_ALL, LC_MESSAGES, LANG). Translations live in locales/<language>.json in this package.

## Usage

Usage (installed: see README.md; or from the folder that holds this package, with
python3 -m airos_tui, or with the path to it):

```text
airos-tui [DEVICE] [-u USER] [--http | --https] [--lang es] [--debug]
airos-tui --discover [--target IP] [--timeout SEC] [--listen SEC] [--json]
          [--active-scan] [--ports PORTS]
python3 path/to/airos_tui [DEVICE] ...          (the folder itself, from anywhere)
```

## The connection screen, first setup and the interface

The password is asked on screen (or taken from the AIROS_PASSWORD environment variable). If
HTTPS does not answer and the web does over HTTP, it asks before sending the user and the
password unencrypted (with http:// before the address, or --http, it does not). Without an
address, the connection screen first offers the devices you connected to lately: their address
(without http://, so that this is asked again) and their user, never a password, in recent.json
in its data folder, readable only by you; they can be forgotten there. With --debug, what it
sends to the device and what it answers goes to debug.log in that folder (only for you, anew
each time), with the passwords and their hashes, the keys, the community, the session's cookies
and its token hidden, and only the size of an uploaded file: to see what a device answers when
something goes wrong. Before any user or password it reads what the device says before its
login, as its web does: an airOS 8 just reset (8.7.x) waits for its first setup, and then,
instead of them, it asks what its web asks, the country, the language of its web and its terms,
and the administrator's new user and password, with its web's rules, and sets it up as its web
does (its API still lets the factory user and password in, but its web never logs in with them
alone). While it has the factory password, its web also offers to set it up from a backup
instead (Upload Backup Configuration), and so does the program: one made by its web (Back Up
Configuration, as System → backups saves them; not one airos-tui saved without the passwords,
which would leave "-" as its password). The device keeps it waiting to be applied, as its web
shows once in; once applied, its user and password are the backup's: the program follows the
device to the IP the backup gives it and asks for them to log in again, as its login page would.
airOS 6.3 does the same on its login page, on its first boot or while it has the factory
password (the country, the language of its web, its terms, and the administrator's new name,
while it is ubnt, and password, with its page's strength meter), and so does the program.
Requires Python 3.10+ and `dialog` (or `whiptail`). Its live screens (graphs, stations,
alignment, airView, the network tools) are drawn with Python's curses, as dialog draws its
boxes, and redrawn in place: only what changes goes to the terminal (a dialog per refresh
cleared the whole screen each time). With dialog, what its screens show (a WPA key, a password…)
is handed to it in a file only you can read, not on its command line, which any user of this
computer can see, and removed afterwards, also if its terminal is closed or it gets SIGTERM
(then it ends as with Ctrl+C, and dialog gives the terminal back); whiptail cannot do that.
The texts are split into lines by the program, to each box's width (the next lines of an item
of a list, or of a "label   value" row, under its text), so that none is lost in a small
window: from 60×18 on; below, it asks for a bigger one. An option too wide for its menu is cut
with "…" and shown whole on the window's last line while it is highlighted; a text too tall,
cut, with an option (?) that shows it whole. The backtitle shows when the box leaves it its
two rows. On Linux's text console (directly, or through tmux on it), whose fonts draw a few
hundred characters, what they lack is drawn with what they have: ⚠ as !, the graphs' bars as
_░▒█.

## The modules

The modules, in three folders by layers (each one only uses the ones above it):

```text
core/                    the base, which knows nothing of the device's pages
  i18n, errors           the translations; the client's errors
  version                the program's version (the package's root re-exports it)
  config                 system.cfg and small helpers (a value, a key, a check, the IPs)
  validation             single values, as each web checks its fields; quick settings
  debuglog               --debug: the file of what is sent and answered, secrets hidden
device/                  the device: its HTTP client and each page of its web as a model
  client, limits         the device's HTTP client; its limits
  discovery              finding it: Ubiquiti's discovery, CDP, LLDP and the active search
  network, templates     network keys and their checks; the firmware's network templates
  netmode, dhcp,         the network mode change and the management VLAN; the LANs' DHCP;
  firewall, advnet       port forwarding and the firewall; VLANs and bridges (airOS 8)
  wireless, services     the Wireless and Services pages, as each web saves them
  radio                  the radio on or off: its wireless interface, as each web does it
  system, firmware       the System page: its settings and maintenance; firmware
  status, graphs         showing the status; the graphs of the web's main page
  tools, stations,       the web's tools; the stations table; airView
  airview
screens/                 the screens: dialog, the application and its menus
  ui                     dialog (and whiptail): its boxes, what they show and how they fit
  app, ...               the application: the main menu (app) and one mixin per menu
                         (apply, network, router, network_advanced, wireless,
                         wireless_security, wireless_advanced, services, system,
                         firmware, tools, nettools, stations, airview); the discovery
                         screen (discovery)
cli                      startup: command line, connection screen and --discover
```

## The simulator's recording

`rust/app-cases/` holds what the Python simulator answers as an airOS 8, so that the Rust one can
be compared with it. With `--seed N`, both draw their session ids and tokens from Python's
`random.Random(N)`, in the same order (the id, then the token), so a recorded request carries a
session that exists when it is sent again; without it they are random. The requests are written
by hand in `tests/sim-cases/airos8.jsonl`, one per line, and are sent in the order of their names
to one simulator. First go the ones that end every session (the reboot, the firmware, the reset
and the first setup), each group with its own login, and then all the others in the session the
first setup opens, with the cookie and the token that seed 1 gives it. `--restart 0` has it answer
right after each change, and `--airview-period 0` gives an airView read per request. What depends
on the clock (uptimes, times, byte counters, the test mode's time left) is recorded as `[..]`,
which matches anything; `/support.cgi`, whose archive holds the time, is left out. After changing
the requests, or the Python simulator's answers, it is recorded again with the command and the
normalizers kept in `rust/app-cases/rust-anything.json`, and nothing in it is edited by hand:

```sh
rust-anything app record . --inputs tests/sim-cases/airos8.jsonl
rust-anything app replay .                     # the Python simulator, then the Rust one
(cd rust && cargo build -p airos-tui --bin airos-tui-simulator)
rust-anything app replay . --build "$PWD/rust/target/debug/airos-tui-simulator --airos 8 \
  --port {port} --seed 1 --restart 0 --airview-period 0"
```

CI replays it against both.

## Random requests to both simulators

The recording holds one airOS 8 and the requests somebody thought of. `tests/compare_sims.py` covers
the rest: it starts the Python simulator and the Rust one with the same random flags, sends both the
same random requests and fails at the first answer that differs. A seed is a device, airOS 8 or
airOS 6, with up to 80 requests: logins, every page, configurations with keys taken away or given
odd values, firewall rules, uploads with odd boundaries and file names, test mode, resets, PPPoE,
changes of address and port (and requests to the old and the new ones), and malformed HTTP. All the
flags that change an answer are drawn but `--restart` and `--airview-period`, which are 0. Every
byte is compared, with the exceptions that the script's docstring lists: above all, a value that the
clock writes may be 5 minutes apart, and a `Content-Length` must be its own body's. Each simulator
runs in a network namespace of its own (`unshare -rn`), so a configuration may ask for any address
or port and nothing leaves the computer. It needs Python 3.15, which the Rust one reproduces: on
another, the error pages of `http.server` differ.

It also fails when it proves nothing:

- A panic of the Rust simulator is a difference, also in a request that neither of them answers: its
  standard error is read after each request, and once more after the last one. It is told with the
  request after which it was seen.
- A run as long as CI's, of 200 devices and 80 requests or more, must get a 200 from every page of
  both versions (`PAGES`, in the script), and in each version a device must give back a
  configuration that it was sent and did not have: on airOS 6 a page gives a 200 and does nothing
  when the token or the button is missing. Otherwise its exit code is 2, and it names what was not
  reached. A shorter run says that it required none of this.
- Its first line names the Rust binary and when it was built. The debug build must not be older than
  a source it was built from (exit code 2); one that `AIROS_SIM_BIN` names may be, as comparing with
  the binary of before is what `--journals` is for.

`tests/test_compare_sims.py`, a suite of the battery, checks the comparison itself, with no Rust
binary: each thing that may differ, on both sides of its limit, with answers written by hand; that
`PAGES` are the pages that the Python simulator serves, so a page added there goes in that list too;
and the panics, with a Python simulator that writes them in the place of the Rust one.

```sh
(cd rust && cargo build -p airos-tui --bin airos-tui-simulator)
python3 tests/compare_sims.py                        # what CI runs: seeds 0 to 199
python3 tests/compare_sims.py --seed 1000 --devices 50
python3 tests/compare_sims.py --seed 17 --devices 1  # one seed again: the same requests
```

A difference is told with its seed, its flags, the request, both answers and the command that
repeats it. It is not corrected until the maintainer knows of it: the Python simulator may be the
one to change. `--rust-flags "--password other"` gives a flag to the Rust one alone, to see the
comparison fail, as CI does at each push.

What a change of the Rust simulator must leave alone beyond its answers is its journal.
`--journals DIR` keeps each seed's, without the fields that no two runs share (`seq`, `t` and
`peer`), so the folders of two binaries are compared as they are:

```sh
AIROS_SIM_BIN=/path/to/the/old/one python3 tests/compare_sims.py --journals /tmp/before
python3 tests/compare_sims.py --journals /tmp/after
diff -r /tmp/before /tmp/after                       # nothing: they journal alike
```

No datagram is in them: the crate's own tests (`tests/discovery.rs`, `tests/journal.rs`) check the
entries of Ubiquiti discovery.

## Where the Rust simulator differs from the Python one

It answers as the Python simulator does on Python 3.15.3, but for this list, which the maintainer
accepted. Any other difference is a fault in one of the two. A new one goes here, with the
maintainer's yes, in the change that brings it.

- **Integers past 64 bits** that it counts with become the nearest 64-bit one, where Python keeps
  every digit: `--test-time` (the time left), airView's channel and width, and, with an absurd start
  time, the uptime and the byte counters. `--seed` takes the largest, whatever its sign, so there the
  session ids are not Python's. A value that it only gives back keeps its digits.
- **Uploads:** RFC 2231 parameters (`filename*=`) and encoded words are not decoded.
- **`Server`** is `lighttpd`, without the Python version that `http.server` adds.
- **`/support.cgi`:** the compressed bytes differ; the files inside are the same.
- **The discovery responder and the announcements** go on when a reply or a frame cannot be made (an
  address such as `999.1.1.1` in the configuration). Python's thread ends there.
- **`--announce`** does not take an interface's alternative name, nor a longer name whose first 15
  bytes are an interface's.
- **It listens only in 127.0.0.0/8**, also when a test asks for another address, and has no HTTPS.
- **Ctrl+C** ends it by the signal; the Python one exits with 0.
- **On standard error**, a request that fails leaves one line, not a traceback.

Its own flags (`--journal`, `--control`, `--bind`, `--sim-passwords`) are not in the Python one.

## Where the Rust program differs from the Python one

The program is being ported module by module, in `rust/units/`. Each one answers as the Python on
3.15.3, but for this list, which the maintainer accepted. Any other difference is a fault. A new one
goes here, with the maintainer's yes, in the change that brings it.

- **A value past 64 bits** becomes the nearest 64-bit integer, where Python keeps every digit: a
  number in the configuration, in an answer of the device or in what the user types, as
  `core/config.py` reads it (`_int`, `_freqs`, `js_parse_int`, `js_int_like`, `js_round`,
  `_fmt_countdown`), the numbers that `device/limits.py` reads itself: a channel's frequencies,
  width and flags, and `_sample`'s values, and the two that `device/client.py` reads itself: the
  time left of a test on airOS 6 (`testtime_left`) and the first number of the firmware
  (`fw_major`). The program goes on with that other number, but every check of a range answers the
  same, and so does whether there is a number. A mask of `board.info` past 64 bits
  (`board.netmodes`, `radio.1.ieee_modes`, `radio.1.caps`) has every bit that the program looks at,
  so every mode and both bands are offered, where Python may find none of them; and a channel width
  past them (`radio.1.chanbw`) is not offered, where Python may offer it. Status shows the nearest
  number's capacities (`dl_capacity`, `ul_capacity`), CPU (`cpuload`, or `cpubusy` of `cputotal`)
  and memory (`totalram`, `freeram`), which `device/status.py` divides by itself, where Python shows
  the whole one's or fails.
- **A number of more than 4,300 digits**, which Python's `int()` refuses, is an error of the antenna
  for the client, with the text of that `ValueError`: the first number of the firmware, the time left
  of a test on airOS 6, and the code and the `ttl` of a ping. In Python it goes up as an unexpected
  error, which ends the program while it connects.
- **JSON nested past 1,000 levels** (`_json`, what an antenna answers): the program raises
  `RecursionError: maximum recursion depth exceeded while decoding a JSON array from a unicode
  string` (`object` for an object), the limit and the text of Python up to 3.13. Python 3.15.3
  decodes as deep as its C stack allows (50,000 levels here), and then raises with another text.
  Dropping a deeper value recurses, and could overflow the 2 MiB stack of a thread, such as the
  discovery's workers that decode what any device of the network answers. The active search takes
  such an answer for that of another web, and goes on. A `recent.json` nested that deep gives no
  recent devices, as a file that cannot be read; Python decodes it as far as its stack allows, and
  past that `recent_devices` ends the program with its `RecursionError`.
- **An escaped lone surrogate in JSON** (`"\ud800"`) becomes U+FFFD, which a Rust text holds in its
  place; Python keeps the surrogate.
- **`last-error.txt`** holds when, in which thread and where the program panicked, and the panic's
  message, not a Python traceback. Of an unexpected error that is no panic, it holds when, in which
  thread, and the error's class and text, as Python names them. One that was there with another mode
  is set to 0600, which Python does not do: it gives that mode only to a file that it creates.
- **The Data folder that the program creates** is 0700 whatever made it and whatever the umask.
  Python leaves the default mode when a backup is the first thing that it saves there
  (`_write_backup`), and an umask that takes bits from the user takes them from its folders too. A
  folder that is already there keeps its mode in both, but for `backups/`, which both set to 0700.
- **The number N of a key past 64 bits** (`dhcpc.N.status`) is an error that names the key, in
  `_indices`, `_find` and `_next_index`, and so is the next one when the last is the largest of 64
  bits. Python goes on with it. Other keys are built from N: with the nearest one, the program would
  read and write another entry.
- **Bridges one inside another** (`iface_side`): the program raises `RecursionError` past 1,000 of
  them, or for one that has itself inside. Python counts every call on the way, its caller's too, so
  it raises a few bridges before: past 987 here.
- **`js_to_fixed` with 23 digits or more** may differ in the last ones: a float does not hold 10^23
  exactly, and Python counts with integers. No caller asks for more than 6.
- **A value of another shape than the program gives** is an error of the port's own: a configuration
  that is not of texts, an interface or PPPoE settings with keys missing or of another kind, headers
  that are not pairs of texts, a body that is neither text nor bytes, a board that is not a `dict`,
  a found device whose fields are of another kind (a `web` that is no `dict`, a MAC that is no
  text), one of this computer's interfaces that is not an index, a name, an IP and a netmask (the
  port reads them all first, where discovery's Python may answer before it reaches one), a number of
  the Wireless page's state that is empty or of another kind, a text, a list, an ACL rule or a peer
  of it of another kind, where a save works with it, a setting of a group of the Services page that
  is no text where one is saved, a key of SSH whose value is no text, a pair of coordinates and a
  list of changes that are not such, and a station's panel whose rows are not pairs. Python gives
  another error, or even answers: its helpers take any `dict`, and with an empty number (`None`)
  `wireless_save` deletes the key on airOS 8 and writes the text `None` on airOS 6, which would go
  to the antenna. Two are no error: a key of SSH that only Python takes as equal to another (1 and
  `True`) is added to the list, and an earlier read of a station's bytes that is not a pair of whole
  numbers counts as missing. Every caller gives the right shape: a `Config`, the interfaces and
  settings that `net_iface` and `pppoe_settings` make, the request's own headers and body, the board
  that `board_info` reads, the devices that discovery's own parsers and merges make, the interfaces
  that `local_ipv4` lists, the settings and the keys that `device/services.py` reads, the
  coordinates that `coordinates` gives, the changes of `Config.diff`, the rows and the bytes of
  `station_rows`, and the state that `wireless_state` reads, with what the menus put in it: none
  leaves a number empty but airOS 6's `rts` and `rx_sens`, which may be.
- **A field of another kind in what the antenna answers to the live screens** (a status, for the
  graphs, and a read of airView) is an error wherever Python raises, but in the port's own words:
  neither its class nor its text is Python's. What was read until then may be left in another way:
  after an error, the screen does not go on with it.
- **A number of the live screens that is too large.** In a read of airView, a whole number that no
  float holds (past 1.8 × 10^308) is an error of the read, in any value that the program takes from
  it. Python raises only when it computes with it: it goes on with one past the grid's end, and one
  among the frequencies or in the ambient noise fails only the views that draw it. One past 128 bits
  is its nearest float, so the frequency axis may lose its labels; and with frequencies past 2^53 a
  label may be of another one. In the graphs, a whole number past 128 bits, or a capacity that passes
  them in bits/s, is its nearest float too: the last bit of a rate may be another one. A capacity past
  1.8 × 10^305 kbps is an infinite point there, and its chart is an error until that point is no
  longer among the last 120, where Python raises as it takes the status.
- **The reason of a TLS error** (`TLS error with {host}: …`) is rustls's, such as `received corrupt
  message of type InvalidContentType` where OpenSSL says `WRONG_VERSION_NUMBER`.
- **The time limit of a request**, over HTTP, counts for each write, where Python's counts for the
  whole sending: a slow upload that goes on is not cut.
- **An answer of the antenna of more than 16 MiB** (AD-61) is an error for the client: `… cut the
  connection or answered badly (BodyTooLong('got more than 16777216 bytes when reading body')).` It
  stops reading there, and does not start if the `Content-Length` says more. Python reads it whole,
  whatever its size.
- **The signature of the TLS handshake** is not checked. OpenSSL checks it, also with Python's
  `CERT_NONE`, but rustls's checks refuse RSA 1024 (E02's AD-39). Neither checks the certificate.
- **An antenna with an old TLS**: the program speaks TLS 1.2 and 1.3 only, with ECDHE and an AEAD
  cipher. Python also opens a web with TLS 1.0 or 1.1, or whose TLS 1.2 has only RSA key exchange,
  DHE or CBC. The program says that it does not support that TLS, and offers the antenna's address
  over HTTP, unless its web answers there by itself (`AirOS::probe`). What the port of that TLS
  answers in the clear is no web over HTTP. The active search goes on with the address's next port,
  and names in a note after its list the addresses with such a TLS where it found no antenna, but for
  those of a device of the list. The note does not say that they are antennas: nobody can tell.
- **What `debug.log` says of a request of the active search that failed** is the class and the text
  of Python's exception when it had no answer (`TimeoutError: timed out`) or was refused
  (`ConnectionRefusedError: [Errno 111] Connection refused`). Over HTTPS, Python's text of no answer
  is another: `_ssl.c:1130: The handshake operation timed out`, or `The read operation timed out`.
  Any other failure has its reason alone, in the words that `AirOS` shows:
  `BadStatusLine('SSH-2.0-x\r\n')`, where Python writes `BadStatusLine: SSH-2.0-x` and a line end,
  or rustls's.
- **A search for the web that fails** (`probe`) leaves the protocol and the port of the address, so
  that it can be asked again. Python keeps the last ones that it tried, and would then ask HTTP
  alone.
- **The name in the TLS handshake (SNI)** is missing when rustls takes the host for no name: an
  address in its short form (`127.1`), one with a zone (`fe80::1%eth0`), a name with a label that
  starts or ends with a hyphen (`-a`, `a-`), one whose last label is a number (`torre.5`). Python
  sends those too. rustls leaves out a final dot (`antena.` goes as `antena`), which Python sends.
  Neither sends an IP address.
- **A host that is not ASCII** is turned into the name that Python gives it (IDNA 2003, which makes
  `ss` of `ß` and `σ` of `ς`) when its letters are Latin (up to U+02AF, U+1E00 to U+1EFF, `ⱥ` and
  `ⱦ`), Greek or Cyrillic (U+0370 to U+052F) and IDNA leaves them as they are. Any other gives
  `Invalid address`, where Python goes on: the 37 letters of those blocks that IDNA changes, such as
  `ª`, `ŀ` and `ϐ`, a combining mark, or another script. So `--discover` says of a target with such
  a name that it is not one that can be resolved.
- **The names that a static binary resolves** (the releases') are those of `/etc/hosts` and of DNS.
  One that the computer finds another way, such as `antenna.local` through mDNS, does not resolve
  there: give its IP. Python, and a build with the system's own library, ask whatever
  `/etc/nsswitch.conf` names. A name that `/etc/hosts` writes with capitals is not found either,
  however it is typed: the program asks for it in small letters, and that binary's C library (musl)
  does not take one for the other. And with no network, a name takes 5 s to fail there, where Python
  fails at once.
- **The words of a failure that the system gives**, in a static binary, are musl's, which writes many
  of them another way. These are examples: `Network unreachable`, `Host is unreachable`, `Operation
  timed out`, `Address in use` and `Out of memory`, where Python says `Network is unreachable`, `No
  route to host`, `Connection timed out`, `Address already in use` and `Cannot allocate memory`.
- **Ctrl+C while a name is being resolved** (`--discover antenna.example`) ends the program at once, by
  the signal, and with `--debug` it does not say where the log is. Python says it, but only obeys when
  the resolver gives up (10 s with a DNS server that does not answer), and then under a traceback.
- **A list that cannot be written** (`--discover`, to a closed pipe or on a full disk) ends the
  program with 1, and it says why. Python ends with 120, under the lines of an internal error.
- **What is said of a command line that both refuse**, with nothing on standard output and the exit
  code 2:
  - Python writes the usage above the error. The program has the error alone.
  - A flag with a value (`--json=1`, `--discover=`, `-h=x`) is `unrecognized arguments: --json=1`,
    where Python says `argument --json: ignored explicit argument '1'`.
  - The choices of `--lang` have no quotes (`choose from en, es`), and no `maybe you meant 'es'?`
    goes before them.
  - An unknown option is named without its value: `--nope` of `--nope=1`.
  - With several unknown arguments, only the first one is named, where Python names them all.
  - With several things wrong, the program tells the first one in the line's order. Python may tell
    another: it leaves the unknown arguments for the end.
- **`-hx`** is an error, as any flag with something after it. Python prints the help.
- **An argument such as `-5` or `-.5`** that is no option's value is one that the program does not
  know, and it ends with 2. Python takes it as DEVICE, as argparse does when no option looks like a
  negative number; with `--target` too, it searches.
- **A shortened option** (`--disc`) is one that the program does not know, and it ends with 2.
  Python takes it when only one option begins so, as argparse does, and otherwise says `ambiguous
  option`, also of `--=x`, as every option begins with `--`.
- **A `--` that an option separates from the DEVICE before it** (`--discover 192.168.1.20 --json
  --`) is one more unknown argument for Python, which names it first and ends with 2. For the
  program it is as any other `--`: with nothing after it, it searches; with something, that is what
  it names.
- **The colors are remembered** (AD-55): `c` changes between the dark and the light ones, and the
  program writes the choice in `settings.json`, in the Data folder, as it writes `recent.json`:
  indent 1, mode 0600, through a new file that takes its place, keeping the names that it does not
  know. The next start takes them from there. Any other `colors`, or a file that cannot be read, is
  dark; a file that cannot be written leaves the change for this run. Neither says anything. Python
  has one set of colors, dialog's, and neither reads nor deletes that file, so both programs go on
  sharing the folder.
- **A control character of the antenna is drawn as `?`, and a tab as a space** (AD-54), in every
  text of the screen: U+0001 to U+001F, U+007F and U+0080 to U+009F. NUL goes away, as Python's
  `_clean` does. In a paragraph a line feed ends the line, and `\r\n` is one line end; in a row both
  are `?`. Python gives dialog those characters as they are, and ratatui would drop them with no
  trace.
- **The user and the password are asked in one form** (AD-51), where Python has a box for each one
  that is not known. When the antenna refuses the login, the form comes back with the user that was
  tried and the reason beside the password, where Python says it in a notice, "Could not log in",
  and then asks for both. An empty user is an error of the form, and going back leaves the antenna:
  neither ends the program, as both do in Python.
- **With no recent device the program starts in the list**, with its other ways to connect. Python
  starts in the address box.
- **What was typed for an address stays there.** After a connection error, Python goes on with that
  user and that password for the next one, and asks for neither.
- **`AIROS_PASSWORD` goes on in each connection** until an antenna refuses it, and is used again after
  each session. In Python a session is the last one, but for the switch from Tools. With a typed
  address and no `-u`, the form comes first, where Python goes on with the user of a recent device
  that failed before.
- **After forgetting the recent devices**, the address box starts with `192.168.1.20`, or with the last
  address tried. Python still offers the newest one that was forgotten.
- **A `recent.json` that cannot be removed** is told in a notice, and the list stays. Python ends with
  a traceback.
- **The searches are in the connection list**, each with its progress in the place of what the last
  one found, and Esc stops one and keeps what answered. In Python they are a screen of their own, and
  only Ctrl+C ends one, with the program.
- **A search that was stopped before anybody answered** leaves the list as it was: what was found
  before, with its age, and where the next search looks.
- **What was found stays** after a connection and after a session, with its age, until another search
  takes its place. Python forgets it as its screen closes.
- **A place that cannot be searched, or ports that are not**, are told beside their field, with what
  was typed. Python shows a box, and what was typed is lost.
- **A bad `--target`** is told in a notice, and then the list offers the other places to search.
  Python also says that no antenna answered there, and names that place beside the one of an active
  search that comes after it.
- **The active search asks where and which ports in one form.** Python has a box for each one.
- **After an active search from the list**, the addresses whose TLS this version does not support are
  told in its notice, as `--active-scan` does.
- **A device that waits for its first setup, or keeps its factory password**, cannot be connected to
  from the list, and its data say that this version cannot do it yet. Python offers it, and does it.
- **In a narrow window**, a found device's row loses its airOS version, then its mode, and then has
  its name cut, and the help line has it whole. In a small one, the reasons why nobody answered a
  search are in the help (`?`). Python's dialog cuts the row at its end, and scrolls the text.
- **The unencrypted connection is asked once** for an antenna while the user tries passwords.
  Python asks again at each try.
- **Connecting can be stopped** while it looks for the web, logs in or reads. The step under way ends
  first, a login with all its requests, and nothing goes after it. One that is stopped while it logs
  in is not remembered in `recent.json`, also when the antenna took the password. In Python, only
  Ctrl+C stops it, and ends the program.
- **What fails once logged in goes back to the list**: the status, the configuration, or an
  unexpected error outside the notices. Python ends with 1 and the error, or with a traceback.
- **Status opens by itself after connecting.** Python opens its menu.
- **Disconnecting goes back to the list**, with that antenna first. Python's "Exit" ends the program.
- **A login that the antenna refuses once connected**, as when its password changed, asks for the
  password again, logs in with it and sends once more the request that was refused (AD-49). Python
  shows the error at each request, and the way out is to connect again.
- **A number or a netmask of more than 4,300 digits typed in a field** is a wrong value, with the
  same reason as any other. In Python it is an unexpected error, that of `int()`.
- **The text of "Unexpected error"** is `Something went wrong in this program. The details are in
  {path}.`, the one of a panic. Python's has the error too, and says that what was prepared is
  still pending.
- **An antenna whose status has a `host` that is no object** is named by its address, with no
  model; and one with a `devmodel` that is no text is shown with no model. Python ends with an
  unexpected error once it has read everything and told its notices: its main menu's title raises it.
- **Status reads the antenna again** every second while it is open (AD-52), from the last status that
  any section read, which it shows first. Python reads it once.
- **Status starts with the link**: both signals with their meters, and the latency, which Python's
  lacks. The rows that it gathers leave their groups, and the device's go after the wireless ones.
- **When a read of Status fails, or takes 3 s**, its last data stay, muted, under a line that says why,
  and it goes on trying. Python shows the error in a box.
- **On airOS 6 the stations, the graphs and airView are not in the panel**, and the help of Status
  (`?`) says where they are, in Python's words. Python has them in its menus, each with a box that
  says it.
- **"Reading the stations…" can be stopped** with Esc: the request under way ends, and nothing goes
  after it. With a list from before, that one stays; with none, the focus goes back to the panel. In
  Python only Ctrl+C stops it, and ends the program.
- **A reading of the stations that fails** is told in a notice, and the last list stays under it.
  Python goes back to its menu.
- **The last list of the stations stays** beside the panel and until another reading, with its age.
  Python forgets it as its screen closes.
- **Graphs offers every station** as the other end. Python offers the first 40.
- **A read of Graphs that fails, the first one too**, or that takes 3 s, leaves its graphs in sight,
  muted, under a line that says why, and it goes on trying. Python has the error in their place, and
  one that fails before them goes back to its menu.
- **In a narrow window** the list of the stations loses its IP column, once the names would have less
  than 16 columns, and then has its names cut; and a sparkline has 30 columns, of 4 points each, where
  the content has less than 69. Python cuts each name at 20 columns, and dialog a row at its end; its
  sparklines have 40.
- **Alignment and airView are sections of the panel**, beside Status and Graphs. In Python they are in
  Tools.
- **Alignment says how far each signal is below its best**, in words and in color: green up to 2 dB
  below it, and yellow from 3. Its figures have ten rows, to read them from the antenna, where the
  window has room for them. Python has the best signal alone, with each figure in its line.
- **A read of Alignment that fails, the first one too**, or that takes 3 s, leaves its figures in
  sight, muted, under a line that says why, and it goes on trying. Python has the error in their
  place, and a first one that fails goes back to its menu.
- **Alignment does not offer a station with no MAC**, as it could not find it again in the next
  status. Python offers it, and then aligns the first one.
- **airView starts in its first view**, with no menu before it. Its views are tabs, and take the whole
  width of the window. Python has a menu of them, and draws them in 100 columns at most.
- **airView's four views share one reading**, which goes on as the view changes. Python reads only
  while a view is open, and not while its menu is.
- **A first status of airView that fails** is told in its place, and read again each second. Python
  shows a box and goes back to its menu.
- **airView's wait starts as its read ends**, as in the antenna's web. Python's starts once it has
  worked out what it read, some 0.12 s later on a small computer when the data are new.
- **An airView that is left while it reads the status asks for no spectrum.** Python looks at its keys
  after both, so it still asks for it.
- **The site survey and Device Discovery can be stopped**, and what answered stays: the request under
  way ends, nothing goes after it, and the list has what was found until then. In Python only Ctrl+C
  stops them, and ends the program.
- **A password that is not given, or that the antenna refuses again, ends what asked for it**: the live
  section, which sends nothing until it is entered again, or the tool. A speed test then sends no
  stop, which would be one more refused login, so the antenna goes on with it until its time. Python
  goes on in the live sections, the site survey, Device Discovery and the speed test, with a refused
  login at each request.
- **The speed test can be stopped while it starts**: its stop goes only if `start` went out and the
  antenna took it. And one that is stopped sends no other ping to the other antenna. Python takes no
  key until it has started, and sends its three pings.
- **The screens never wait for the antenna** (AD-50). A section can be left while its request is
  under way: the request ends, nothing of it goes after, and what it gets is not shown. Python's
  screen waits for the answer.
- **Ctrl+C waits for the request under way**, says "Disconnecting…" meanwhile, and writes
  `recent.json` again as the session ends; a second Ctrl+C leaves at once and writes nothing.
  Python's cuts the request, and leaves the file as it was written on connecting.
- **A panic of the program leaves the screen working**, under a notice that says where the report
  is. A second one with nothing drawn between both ends the program with 1, and says it on standard
  error. Python shows a slip in a box, but one that is raised out of a menu's action ends the
  program with a traceback.
- **With no terminal**, for the keys or for what is drawn, the program says "The screens need a
  terminal." on standard error and ends with 1. Python ends with 0 and says nothing.

The recording of `core-config` leaves the numbers past 64 bits out, and its `tests/config.rs` holds
what the port does with them. Those of `device-limits` and `device-client` leave out the numbers
that `limits.py` reads past 64 bits, the deep JSON and the lone surrogates, which their
`tests/limits.rs` and `tests/client.rs` hold. Those of `device-netmode` and `device-wireless` leave
out the numbers past 64 bits too, which their `tests/netmode.rs` and `tests/wireless.rs` hold, and so
do those of `device-airview` and `device-tools`, with their `tests/airview.rs` and `tests/tools.rs`.
Those of `device-services`, `device-status` and `device-stations` leave them out as well: the
`tests/status.rs` of `device-status` holds what the port does with the ones that `status.py` divides
by itself, and `core-config` reads every other one of the three, so its `tests/config.rs` and
`tests/py.rs` hold them.

## The Rust program's interface

`airos-tui` opens it when its command line asks for no search: on the list of the recent devices or,
with DEVICE, connecting to it. Two threads do its work, and they only send each other messages
(`channel`, C19): the main one draws, takes the keys and answers the questions, and the session's is
the only one that asks the antenna something once it is chosen. The main one waits for a key, 50 ms
at most, and for nothing else. A search from the list has a thread of its own, while there is no
session: it resolves the place's name, asks, and leaves what it finds where the main one takes it.
Esc sets its flag and waits for nothing, so one whose name does not resolve is left behind. Each
crate's `lib.rs`, and the `mod.rs` of `ui`, `app` and `sections`, say what each module does and
which ones it may import (`rust/airos-tui/tests/modules.rs`); nothing in `app` or `ui` knows a
section:

```text
crates/airos-tui-flows/  what the program does with an antenna, with no screen
  channel                the commands, numbered, and the events of each one
  runner                 the session's thread: a command at a time, a panic of one included
  session, connect, ...  what each command does; asking and prompt, what it asks the user
  sections, stations     the live sections, Graphs and Alignment with their question, airView with its
                         message if it does not run; and the stations, read twice
  look                   what the units give of a status, for the thread and for who draws it
airos-tui/src/
  ui/                    what every screen is drawn with: the widgets, the window, the terminal
    form, valuebox       a form of the flows, also as a box of one field; a list in a box
    list/                rows, or groups of them; columns, what becomes of each one in a narrow window
    sheet                a page of groups of rows, whose values change in place, some with a sparkline
    figure               the signals of a link, to read from afar: big where there is room for them
    said                 the line over data that are old, and their age
    asked                a question of a flow, with where its answer goes
  app/                   the interface
    section              what a section of the program gives: its drawing, its keys, its events
    link                 the commands sent and not ended: live, stopped or left
    state                all that it holds, what is over what, and what waits for the session's end;
                         and what each key and each event does to it, and its drawing
    run                  its turns: a key, every event, a drawing; and what a panic leaves
    open                 the interface on this terminal, and its exit code
  sections/              what stands in it
    antennas, known      which sections there are, by the antenna's airOS; what this run knows for
                         connecting: its command line, AIROS_PASSWORD and what happened since
    connect/, program    the list before connecting; the colors, the panel, the help, the version
    searching            a search from the list: what it asks with, its thread, and what asks where
    found                what the searches found, which stays while the list comes and goes: its
                         rows, and a device's data
    live                 whether a live section's data are of now, and what is said if they are not
    status/              Status: its groups of rows, and what it shows of the last status read
    stations             the stations, or the access point, and the data of each one; the last list,
                         which stays
    graphs               both ends of the link, live, each time from the first point
    alignment            the signal of each side, live, and how far it is below its best
    airview              the spectrum in four views, which are tabs over one reading
  ends                   what ends it from outside: SIGHUP, SIGTERM, SIGINT, no terminal any more
  cli, discover          the command line; the searches with no screen
  searches               what those searches and the list's say and ask in the same way
```

An end from outside waits for nothing. It takes the screen's lock, so that no drawing is half way or
comes after, leaves the screen, says where `debug.log` is, and exits with its code: 129, 143, 0, and
1 for a terminal that went away with SIGHUP ignored, which crossterm does not tell. A second SIGHUP
or SIGTERM does what the system does with it, also while the first one waits for a terminal that is
held. A signal that was ignored as the program started stays so.

`rust/airos-tui/tests/` runs it in three ways: with a window and keys of the test and commands that
a script answers (`app.rs`, `asked.rs`, `list.rs`, `status.rs`, `stations.rs`, `graphs.rs`,
`alignment.rs`, `airview.rs`), on the real thread with a web of the test (`connected.rs`,
`connecting.rs`, `live.rs`), and as a program in a pseudo-terminal (`ends.rs`, `opens.rs`). The
searches of the list have a network of the test, which gives the addresses, the names and the
answers, or this computer's, on 127.0.0.x or in a namespace (`searching.rs`, `found.rs`).
`groups.rs` sees that Status has each row of Python's `format_status`, once; `stations.rs` and
`graphs.rs` compare what they draw with what `stations_menu` and `graphs_screen` show, and
`alignment.rs` and `airview.rs`, with the texts of `align_text` and `airview_text`.

## The Rust program against the Python's

Five checks run the Rust `airos-tui` beside the Python program or in its place, all in network
namespaces of their own (`unshare -rn`), so that nothing leaves the computer:

- `tests/compare_programs.py` runs the same search with both programs, each with a simulator of its
  own, and compares their exit codes, all that they print and the entries of their `debug.log`: the
  table, the JSON, the errors, in both languages, a range asked address by address, the active search
  of airOS 8 and 6, one with no privilege for CDP and LLDP, a computer with no IPv4 address, a web
  that never ends its answer beside the antenna, two ended with Ctrl+C, and the options of the
  interface that both refuse, with a search or without. Its docstring lists what may differ: an
  uptime, the usage that argparse writes above an error, the path of the Data folder and, in
  `debug.log`, the times, the version and the words of a failure. Each case also says what must come
  of it, as two programs that find nothing print the same.
- `tests/compare_journals.py` does the same with what they send. Each program searches for a
  simulator of its own, with the same `--seed`, and the journals that the simulators keep must be the
  same: every request, with its headers in order, and every datagram, in two sequences, as two threads
  send them. The cases are airOS 8 and 6, over HTTP and behind a TLS front (`tests/tls_front.py`), a
  closed port before the antenna's, a web that only sends to its HTTPS, one that is no antenna, and
  discovery of one address, of a range where two answer, and together with the active search. What may
  differ is what the contract lists (C12), and nothing else: each line of it is in the script, beside
  what does it. A case also names the exit code and an entry of each journal: without them nothing is
  proved, and the script ends with 2, not with 0 or 1.

  Its journeys go through the screens of both, each program in a tmux of its own, of 98×30, step by
  step (C21): the keys of each one, and the text that its screen then shows. A step may change the
  simulator before its keys, so that it forgets its sessions, has another password, or gives the
  same spectrum each time. A journey may start with recent devices, the same ones for both. Each
  journal is cut where each step ends: once no request comes for half a second or, where the Rust
  program goes on reading Status, or both read in a live step, right after one more read, as the
  next one is its whole wait away; in airView, after one more spectrum, as its status goes just
  before it. In each step both must send the same requests in the same order; in a live one, the
  same distinct requests, each first in the same order, and as often, within 20 %. Those are Graphs,
  open for 5 s, Alignment, for 3, and airView, for 10. With fewer than three requests in either
  journal, a live step proves nothing, and the script ends with 2. A step names what else it has,
  which is taken out before: the Python's daily check for a new firmware (until E08), the login and
  the request once more after a new password, and Status read each second, whose mean time must be
  1 s within 20 %. One that is named and is not there is a difference too. A step that searches says
  whether it must send datagrams or requests: with none in one of the journals, the script
  ends with 2. There are eleven journeys: an antenna by its address, with another one among the
  recent devices, and its Status, Alignment and airView; a wrong password and then the right one; an
  antenna with only HTTP, refused and then taken; a lost session, also with another password;
  airOS 6, its Status and Alignment, over HTTP, and over HTTPS by its address alone, behind a front
  that takes only the TLS of 6.3.26 (1.2, with `ECDHE-RSA-AES256-GCM-SHA384`); a closed port and
  then another address; a search at `--target`, again and at another address, and the connection to
  what it finds; the active search of an antenna that does not answer discovery; and the stations of
  an access point, the data of one, a second reading, and Graphs. They run one at a time, as their
  seconds are compared. Each later epic adds its journeys there.
- `tests/compare_random.py` runs both programs on what nobody thought of writing as a case, and
  compares their exit codes, both outputs, the entries of `debug.log` and all that they send. A seed
  is one of four kinds: random webs, over HTTP and over HTTPS, random datagrams of discovery, both
  together, or a random command line, most of them wrong. Its webs and its antennas are the script's
  own, and it has no simulator. Of a command line it compares only what is sent over TCP, with webs
  that hear it at the addresses and ports that the line may ask, and give no answer: how many
  addresses of a range get a datagram in a `--timeout 1e-3` depends on the time, and the kinds with
  datagrams compare those. Between the Python and the Rust it lets pass the times, the version, the
  path of the Data folder and, of the list above (Where the Rust program differs from the Python
  one), only the words of a failed request in `debug.log` and what is said of a command line that
  both refuse: there the Rust's error must be that of the first thing wrong in the line's order,
  which is the one that the Python's parser gives for the shortest start of the line that it
  refuses. Its command lines leave out what that list has as done in another way: `-hx`, `-5`, a
  shortened option, a `--` that an option separates from DEVICE, and a host in full-width digits. A
  `--` before `--discover` is out too: it makes DEVICE of it, and both open their screens. The script
  ends with 2 when the searches of a kind list no antenna.
- `tests/test_neighbors_netns.py`, with `AIROS_TUI_BIN`, checks the Rust program in the place of the
  Python one, with real CDP and LLDP frames between two interfaces. It then looks also at the four
  multicast groups in `/proc/net/dev_mcast` (frames arrive through a veth with no group joined) and
  at what the search of every network sends through each link. With either program, it runs the
  active search on a link of its own, with real ARP: the MAC that it gives, whom it asks (never this
  computer), and the note on a network that is too big.
- `tests/test_networks_netns.py`, with `AIROS_TUI_BIN`, does the same with the three situations of
  this computer and its network (Discovery, above): several addresses, at the other end of whose links
  it sees what each search asks and from which address, none, and webs that never end their answer,
  over HTTP and HTTPS, with the time that each one took in `debug.log`. Its antenna is its own, as
  the Rust simulator takes addresses of 127.0.0.0/8 only. What looks inside the Python program, and
  its screen, it checks of that one alone.

The five refuse a binary that is older than a source it was built from, as the battery does with the
simulator, also one that `AIROS_TUI_BIN` names. None goes in the battery with the Rust program: CI's
`rust` job runs them, and sees the first one fail when the Rust program asks nobody; a release runs
all but the random one on its own binaries (The releases of the Rust programs, below). That the
second one sees each difference is proved in the battery, by `tests/test_compare_journals.py`: with
journals written by hand and, with `AIROS_SIM=rust`, with the Python program in the Rust one's
place, which must be equal, with its own keys and no named difference, and with copies of it that
send a header in another place or read the status once more on entering Status, which must not. It
also sees that nothing is left of a journey that cannot be gone through, nor of one that Ctrl+C ends.
`tests/test_compare_random.py` does the same for the random one, with no Rust binary.

CI's seeds are the same at every push. A seed that differs is told with its command line, both
values and the command that repeats it, and it is not corrected, nor let pass, until the maintainer
knows of it. With `--rust` twice, the script compares two builds of the Rust program, as a change
that must alter nothing needs: then only the times, the version and the path of the Data folder may
differ.

```sh
(cd rust && cargo build -p airos-tui)                # the program and the simulator
AIROS_TUI_BIN=rust/target/debug/airos-tui python3 tests/test_neighbors_netns.py
AIROS_TUI_BIN=rust/target/debug/airos-tui python3 tests/test_networks_netns.py
python3 tests/compare_programs.py                    # every case, at the same time
python3 tests/compare_programs.py "Ctrl+C" Spanish   # the ones whose names hold one of these
python3 tests/compare_programs.py --rust-flags "--timeout 0"   # to see it fail: exit code 1
python3 tests/compare_journals.py                    # every case (or CASE, as above); tmux and dialog
python3 tests/compare_journals.py "a lost session"   # the journeys whose names hold that
python3 tests/compare_journals.py --rust "python3 -m airos_tui"   # in the Rust one's place: equal
python3 tests/compare_random.py                      # what CI runs: 270 seeds
python3 tests/compare_random.py --kind cli --seed 1000 --count 50   # others
python3 tests/compare_random.py --rust /path/to/the/old/one --rust rust/target/debug/airos-tui
```

The tests of `rust/` that ask `python3` compare with the one in `PATH`. Where an older one answers
otherwise (its Unicode, its `http.client`, its `urlsplit`), a test leaves that part out and says so
on its standard error; with `AIROS_WHOLE_PROOF` set, as in CI's `rust` job, which installs 3.15.3
before its first test, it fails instead.

## The releases of the Rust programs

A 0.x of the Rust programs is a GitHub release with the tag `rust-v<version>`, marked as a
pre-release, so that the Python's last one is still the latest. It has four static binaries,
`airos-tui` and `airos-tui-simulator` for aarch64 and x86_64, and their `SHA256SUMS`. Nothing goes to
crates.io before 3.0.0, and `publish.yml`, which sends the Python to PyPI, builds nothing for a tag
that does not start with `v`.

`.github/workflows/release-rust.yml` makes it, never a build by hand, which would hold the paths of
its builder's home. The tag that the maintainer pushes starts it:

1. The tag must be the version of `rust/airos-tui/Cargo.toml`. If it is not, nothing is built.
2. Each architecture is built on a runner of its own, with the release profile of `rust/Cargo.toml`.
   `tests/check_release.py` looks at both binaries: static, with no path of a person's home, and
   they run; `airos-tui --version` says that version. `compare_programs.py`, `compare_journals.py`,
   `test_neighbors_netns.py` and `test_networks_netns.py` then run on those same files, and the test
   of `airos-tui-io` on this computer's interfaces, built for musl.
3. A draft takes the files that were proved, with the notes of `rust/release-notes.md`.

A push to `rust-port` that changes anything in `rust/` but its documents (`.md`), the workflow or
`check_release.py` runs all but the draft, so a dependency that breaks the static build is seen
then. `tests/test_release.py`, a suite of the battery, checks `check_release.py`, with binaries made
by hand, the release profile, that no package of `rust/` can go to crates.io, that README.md and the
notes name this version and no other, and `bench.py --only`.

The maintainer measures the draft's aarch64 binary on the uConsole, on its charger and with nothing
else running, writes both measures in a copy of the notes, with their date and computer, and
publishes it. The repository's `rust/release-notes.md` keeps its marks, `TO MEASURE` and `TO WRITE`,
for ever: every later draft takes that file, and would carry the measures of this one. In an empty
folder, with `$REPO` the repository's:

```sh
gh release download rust-v0.1.0 --repo Nibblex/airos-tui
sha256sum -c SHA256SUMS && chmod +x airos-tui-aarch64
python3 "$REPO/tests/bench/bench.py" --only start,size --program "$PWD/airos-tui-aarch64"
cp "$REPO/rust/release-notes.md" notes.md            # and both measures, in this copy
gh release edit rust-v0.1.0 --repo Nibblex/airos-tui --notes-file notes.md
gh release edit rust-v0.1.0 --repo Nibblex/airos-tui --draft=false --latest=false
```

A draft does not keep `--latest=false`, so publishing it says so again.

## The suites on the Rust simulator

The suites (`tests/test_*.py`) and the e2e scenarios start the Python simulator unless
`AIROS_SIM=rust` says otherwise: then it is the Rust one, the debug build of `rust/` or the binary
that `AIROS_SIM_BIN` names (a relative path, from the current folder; it is never looked up in
`PATH`). A scenario starts either of them as a process. A suite, though, has the
Python one inside its own process and reads and changes its device's state directly (its
configurations, its sessions, what it did), so with the Rust one `tests/_common.py` gives it
`tests/sim_rust.py` instead, with the same names. It starts the binary with `--control`, and each
read or write of the device is a request to its control API: `GET` and `POST /__sim/state`, and
`POST /__sim/call` for the device's methods. That API exists only with `--control`. It answers also
while the device restarts, it does not end a test mode, it is not in the journal, and a field or a
method it does not know is an error, so a suite never checks the Python one unseen. The binary ends
at `POST /__sim/stop` or when its standard input closes, so none outlives its suite. The hashes of
the passwords that a suite's simulators make are shared in a file (`--sim-passwords`), in the
tests' work folder and deleted at the end. The cases that only the Python simulator can serve (its
HTTPS, its functions and its page handler called directly, an address out of 127.0.0.0/8) are in
`PYTHON_SIM_ONLY`, in `tests/_common.py`, each with its reason: with the Rust one they are skipped,
and it says so (but the HTTPS device of `test_discovery`, one of four that the same checks look at,
which stays the Python one).

A battery says which simulator it proved, and is red when that is not so:

- The first line of `tests/run.py` names the simulator and, of the Rust one, the binary and when it
  was built. Its total counts the cases skipped, and apart from them the QEMU suites that skip
  themselves. It fails when the cases skipped are not those of `PYTHON_SIM_ONLY` whose suites ran,
  or when any is skipped on the Python simulator.
- With `AIROS_SIM=rust`, no suite starts when the binary, the debug build or `AIROS_SIM_BIN`'s, is
  older than a source it was built from, when one of them is gone, or when nothing says which they
  are. They are the ones that cargo lists in the `.d` file beside the binary or, if it has none, in
  the debug build's. Two things go unseen: a dependency changed in `Cargo.toml` or `Cargo.lock` with
  no build after it, and an old binary copied without its date (`cp` without `-p`).
- It fails, and its total says why, when a suite or a group of scenarios prints a `FAIL`, whatever
  its exit code; when one checks nothing, but for a QEMU suite that says what it is missing (the
  check that closes each group of scenarios does not count, and each scenario has one that fails if
  it waited for no screen); when `--e2e` finds no groups; and, in a whole run, when a
  `tests/test_*.py` is not in its list (`SUITES`).
- With `AIROS_SIM=rust`, the Python simulator's `make_server` and `main` refuse: the suite that
  calls them fails, even if it catches the error. Only `test_discovery`'s device gets the real
  ones.
- A simulator that ends by itself once it has started fails its suite, also when that is only seen
  as the suite ends (the suite then leaves with `os._exit`, so `--coverage` loses its lines). The
  e2e scenarios are left out: one sees it only if a request of its own fails.
- What would change a copy and not the simulator is an error: to write inside a session, at that
  line; to change a table of the Python simulator, at the next start. Only the keys of `BOARD`
  reach the binary.

`tests/test_harness.py` checks all this, with suites of a few lines.

```sh
(cd rust && cargo build -p airos-tui --bin airos-tui-simulator)
AIROS_SIM=rust python3 tests/run.py --e2e
```
