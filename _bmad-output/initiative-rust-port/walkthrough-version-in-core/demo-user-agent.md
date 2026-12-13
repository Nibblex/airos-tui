# Demo: the User-Agent the antenna receives (block 5)

airos-tui's own client (AirOS.login) against the Python simulator (airOS 8, 127.0.0.231:18231, -v), with --debug's log on; commit 57a57d3. The simulator's credentials are its defaults; debuglog hides the password and the session cookies.

```text
airos-tui --debug, 2026-12-13 04:47:55: passwords, keys, hashes and session cookies shown as ***

04:47:55.757 POST http://127.0.0.231:18231/api/auth → 200 (0.01 s, 1776 bytes)
  > User-Agent: airos-tui/2.1.1
  > Accept: */*
  > Connection: close
  > Origin: http://127.0.0.231:18231
  > Referer: http://127.0.0.231:18231/
  > Content-Type: application/x-www-form-urlencoded
  > username=ubnt&password=***
  < Server: lighttpd Python/3.15.3
  < Date: Sun, 13 Dec 2026 07:47:55 GMT
  < Content-Type: application/json
  < Content-Length: 1776
  < Set-Cookie: AIROS_68D79A98FBFF=***; Path=/; HttpOnly
  < Set-Cookie: ok=***; Path=/
  < X-CSRF-ID: ***
  < {"fullVersion": "WA.ar934x.v8.7.19.48279.250811.0636", "readOnlyUser": false, "boardinfo": "board.name=LiteBeam 5AC (simulated)\nboard.sysid=0xe7f9\nradio.1.txpower.max=25\nradio.1.txpower.min=-4\nradio.1.chanbw=10,20,30,40,50,60,80\nradio.1.ccode=484\nradio.1.def_antenna=1\nradio.1.antenna.1.id=1\nradio.1.antenna.1.gain=16\nradio.1.antenna.1.builtin=1\nradio.1.antenna.1.name=Built in - 16 dBi\nradio.1.antennas=1\nradio.1.ieee_modes=5\nradio.1.ptp_only=1\nradio.1.ptmp_only=1\nradio.1.ptp_sta=1\nradio.1.ptmp_sta=1\nboard.netmodes=7\nboard.phycount=1\nboard.hwaddr=68D79A98FBFF\nboard.reboot=40\n… (1776 characters)

```

Simulator, -v:

```text
[sim] "POST /api/auth HTTP/1.1" 200 -
```
