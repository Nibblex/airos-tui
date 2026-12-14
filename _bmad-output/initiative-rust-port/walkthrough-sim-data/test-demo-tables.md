# Test and demo: the tables in use (block 9)

Commit f6cbabf. A scratch binary builds, from `tables.rs`, what `Device.__init__` builds from `data.py` (`device.py:36-42`): `COMMON_CFG` + the network template + the version's extra keys, parsed as `cfgfile.parse_cfg` does (a copy inline here, `sim-cfgfile` is story 5), then `STATION` for a station; for airOS 8 and 6, bridge and router, access point and station. And `board.info` for 8 and 6 (`web8.py:84`, `web6.py:52`). Each written as `json.dumps` writes it; `python3 -I` (3.15.3) does the same with the repository's `data.py` and `cfgfile.parse_cfg`.

Result: the ten outputs are identical (`diff` empty). Summary:

```text
airOS 8, bridge            164 keys  radio.1.mode=master   netmode=bridge  wpasupplicant.status=disabled
airOS 8, bridge, station   164 keys  radio.1.mode=managed  netmode=bridge  wpasupplicant.status=enabled
airOS 8, router            169 keys  radio.1.mode=master   netmode=router  wpasupplicant.status=disabled
airOS 8, router, station   169 keys  radio.1.mode=managed  netmode=router  wpasupplicant.status=enabled
airOS 6, bridge            129 keys  radio.1.mode=master   netmode=bridge  wpasupplicant.status=disabled
airOS 6, bridge, station   137 keys  radio.1.mode=managed  netmode=bridge  wpasupplicant.status=enabled
airOS 6, router            134 keys  radio.1.mode=master   netmode=router  wpasupplicant.status=disabled
airOS 6, router, station   142 keys  radio.1.mode=managed  netmode=router  wpasupplicant.status=enabled

board.info (airOS 8), first lines:
board.name=LiteBeam 5AC (simulated)
board.sysid=0xe7f9
radio.1.txpower.max=25
radio.1.txpower.min=-4
radio.1.chanbw=10,20,30,40,50,60,80
… 29 lines
```
