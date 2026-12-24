//! The rows of Status as data, group by group, and their text. A screen finds a row by its name,
//! which is the same in every language, as its label is not.

use airos_tui_core_config::port::py;
use airos_tui_core_i18n::port::catalog::tr;
use serde_json::{Value, json};

/// What a row says. Each one is once at most in a group.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RowName {
    // The device.
    Name,
    Model,
    /// The other end's too, whose label is "Version".
    Firmware,
    NetworkRole,
    /// Its label also says whether the clock is synchronized.
    Date,
    Ntp,
    Uptime,
    Cpu,
    Memory,
    Uisp,
    // Its wireless link.
    Mode,
    Ssid,
    Frequency,
    ChannelWidth,
    IeeeMode,
    Security,
    TxPower,
    NoiseFloor,
    Distance,
    CoordinateDistance,
    /// A warning, with no label: both distances do not match.
    DistanceMismatch,
    /// A warning, with no label: its web warns of the distance.
    DistanceLimit,
    Bytes,
    TddFraming,
    Cinr,
    ServiceUptime,
    Signal,
    Ccq,
    Rates,
    Capacity,
    AirmaxQuality,
    Links,
    // The Ethernet ports, whose names are in the label of their speed.
    EthernetSpeed,
    CableLength,
    CableSnr,
    // The GPS.
    Satellites,
    GpsSignal,
    Location,
    Altitude,
    // The other end, or a station.
    LastIp,
    ConnectionTime,
    // A station alone (`device-stations`).
    Mac,
    RemoteSignal,
    Noise,
    Latency,
    DownlinkCapacity,
    UplinkCapacity,
    AirtimeTx,
    AirtimeRx,
    ThroughputRx,
    ThroughputTx,
    LinkPotential,
}

/// A row, in the language in use.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// None for a connected device or an address.
    pub name: Option<RowName>,
    pub label: String,
    /// As the antenna answers it, or a text.
    pub value: Value,
}

impl Row {
    /// Its value as it is shown.
    pub fn text(&self) -> String {
        py::py_str(&self.value)
    }

    /// `(label, value)`, a tuple of the bridge.
    pub fn to_value(&self) -> Value {
        json!({ "$tuple": [self.label, self.value] })
    }
}

/// A row whose label is a msgid. One with no value is not shown.
pub fn row(name: RowName, label: &str, value: impl Into<Value>) -> Row {
    Row {
        name: Some(name),
        label: tr(label, &[]),
        value: value.into(),
    }
}

/// Takes out the rows with no value: `None`, or an empty text, list or dict. (A 0 and a `False` stay.)
pub fn shown(mut rows: Vec<Row>) -> Vec<Row> {
    let empty = [json!(null), json!(""), json!([]), json!({})];
    rows.retain(|row| !empty.contains(&row.value));
    rows
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum GroupName {
    /// The first one, with no heading.
    Device,
    Wireless,
    Ethernet,
    Gps,
    /// The other end, whose heading says its name; with no rows when only its other groups have some.
    OtherEnd,
    OtherWireless,
    OtherEthernet,
    OtherGps,
    /// Each connected device: its label is its MAC and its name, and its value, the data.
    Stations,
    /// Each interface with its address.
    Addresses,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub name: GroupName,
    /// In the language in use.
    pub heading: String,
    pub rows: Vec<Row>,
}

impl Group {
    pub fn new(name: GroupName, heading: String, rows: Vec<Row>) -> Self {
        Self {
            name,
            heading,
            rows,
        }
    }

    /// A row's lines of text.
    fn lines(&self, row: &Row) -> Vec<String> {
        let (label, value) = (&row.label, row.text());
        match self.name {
            GroupName::Device | GroupName::Wireless | GroupName::Gps => {
                vec![format!("{label:<21} {value}")]
            }
            GroupName::Addresses => vec![format!("{label:<8}{value}")],
            GroupName::Stations if value.is_empty() => vec![label.clone()],
            GroupName::Stations => vec![label.clone(), format!("    {value}")],
            _ => vec![format!("{label:<22}{value}")],
        }
    }
}

/// The text of some groups, with an empty line before each heading.
pub fn joined(groups: &[Group]) -> String {
    let mut out = Vec::new();
    for group in groups {
        if group.name != GroupName::Device {
            out.extend([String::new(), group.heading.clone()]);
        }
        out.extend(group.rows.iter().flat_map(|row| group.lines(row)));
    }
    out.join("\n")
}
