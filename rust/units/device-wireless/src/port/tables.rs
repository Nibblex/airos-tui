//! The Wireless page's tables, as the webs have them: `airos_tui/device/wireless.py`'s public
//! constants. `tests/wireless.rs` compares them with the Python's.

use airos_tui_core_config::port::py::Pattern;
use airos_tui_core_i18n::port::catalog::n_;

/// airOS 8's `settings.CHANBW`.
pub const CHANBW_AUTO_AP: i64 = -1;
pub const CHANBW_AUTO: i64 = 0;
/// airOS 8's `ack._minAck`.
pub const V8_MIN_ACK: i64 = 31;
/// Metres per microsecond, there and back.
pub const LIGHT_HALF: i64 = 150;
/// airOS 8's `atpc_rssi_min`, `_default` and `_max`.
pub const ATPC_TARGET: (i64, i64, i64) = (26, 36, 46);
pub const V8_LOCKED_COUNTRIES: [i64; 6] = [300, 360, 392, 724, 764, 792];
pub const V8_UNLOCKED_COUNTRIES: [i64; 1] = [1125];
pub const EU_LOCKED_CC: i64 = 46;
/// `regdomain.requiresETSI()` on airOS 8 and `requiresCE()` on airOS 6: the same list.
pub const ETSI_COUNTRIES: [i64; 32] = [
    40, 56, 100, 191, 196, 203, 208, 233, 246, 250, 276, 300, 348, 352, 372, 380, 428, 438, 440,
    442, 470, 528, 530, 578, 616, 620, 642, 703, 705, 724, 752, 826,
];
/// The countries whose page has no "Change" button on airOS 6 (`is_changeable_country()`), besides
/// `ETSI_COUNTRIES`.
const V6_OTHER_FIXED: [i64; 7] = [840, 630, 360, 804, 756, 764, 643];
/// airOS 8's `getNoAckDistance()`: a channel width, and the farthest distance it allows, in metres.
pub const NO_ACK_DISTANCE: [(i64, i64); 7] = [
    (10, 37500),
    (20, 22500),
    (40, 22500),
    (80, 22500),
    (30, 15000),
    (60, 15000),
    (50, 18000),
];
/// airOS 6's radio capabilities (`radio_cap_11n_no_ht40` and `radio_cap_fast_clock`).
pub const V6_CAP_NO_HT40: i64 = 1024;
pub const V6_CAP_FAST_CLOCK: i64 = 8192;
/// Each value and its name, a msgid where the web translates it, as in the tables below.
pub const V8_RATES: [(&str, &str); 5] = [
    ("-1", n_("Automatic")),
    ("2", "2x (QPSK)"),
    ("4", "4x (16QAM)"),
    ("7", "6x (64QAM)"),
    ("9", "8x (256QAM)"),
];
pub const STA_PRIORITIES: [(i64, &str); 4] = [
    (0, n_("High")),
    (1, n_("Medium")),
    (2, n_("Base")),
    (3, n_("Low")),
];
pub const TDD_DURATIONS: [(i64, &str); 5] = [
    (0, n_("Flexible (legacy)")),
    (1, n_("Flexible")),
    (5000, n_("Fixed 5 ms")),
    (8000, n_("Fixed 8 ms")),
    (10000, n_("Fixed 10 ms")),
];
pub const V6_SECURITY: [(&str, &str); 8] = [
    ("none", n_("None")),
    ("wep", "WEP"),
    ("wpa", "WPA"),
    ("wpatkip", "WPA-TKIP"),
    ("wpaaes", "WPA-AES"),
    ("wpa2", "WPA2"),
    ("wpa2tkip", "WPA2-TKIP"),
    ("wpa2aes", "WPA2-AES"),
];
pub const V6_PAIRWISE: [(&str, &str); 6] = [
    ("wpa", "TKIP CCMP"),
    ("wpa2", "TKIP CCMP"),
    ("wpatkip", "TKIP"),
    ("wpa2tkip", "TKIP"),
    ("wpaaes", "CCMP"),
    ("wpa2aes", "CCMP"),
];
/// airOS 6 keeps each part on its own page, and a change saves only the page it is on: a page, and
/// the fields it has. The others are on `link`.
pub const V6_PAGES: [(&str, &[&str]); 3] = [
    (
        "advanced",
        &[
            "rts",
            "distance",
            "ack_auto",
            "aggr_on",
            "aggr_frames",
            "aggr_bytes",
            "mcast_data",
            "mcast_enh",
            "isolation",
            "rx_sens",
        ],
    ),
    ("airmax", &["polling", "sta_priority"]),
    ("acl", &["acl_rules"]),
];
pub const V6_PAGE_ORDER: [&str; 4] = ["link", "advanced", "airmax", "acl"];
/// The generic antennas that airOS 8's web adds for the dual-band Bullet AC, none of them built in:
/// the id, the name, the gain and the band.
pub const GENERIC_ANTENNAS: [(i64, &str, i64, i64); 6] = [
    (100, "Omni", 13, 1),
    (101, "Omni", 13, 2),
    (102, "Dish", 24, 1),
    (103, "Dish", 34, 2),
    (104, "Sector", 17, 1),
    (105, "Sector", 22, 2),
];
pub const BULLET_AC_SYSIDS: [&str; 2] = ["0xe2c5", "0xe2c7"];
pub static MAC_RE: Pattern = Pattern::new(r"\A(?:[0-9a-fA-F]{2}:){5}[0-9a-fA-F]{2}\n?\z");
/// `_ACL_KEY_RE`: a key of a rule of the MAC ACL.
pub static ACL_KEY_RE: Pattern = Pattern::new(r"\Awireless\.1\.mac_acl\.\d+\.");

/// `country in ETSI_COUNTRIES`.
pub fn etsi(country: i64) -> bool {
    ETSI_COUNTRIES.contains(&country)
}

/// `V6_FIXED_COUNTRIES`: whether airOS 6's page keeps that country as it is.
pub fn v6_fixed_country(country: i64) -> bool {
    etsi(country) || V6_OTHER_FIXED.contains(&country)
}

/// The value beside `key` in one of these tables.
pub fn beside<K: PartialEq, V: Copy>(table: &[(K, V)], key: &K) -> Option<V> {
    let found = table.iter().find(|(k, _)| k == key);
    found.map(|(_, value)| *value)
}
