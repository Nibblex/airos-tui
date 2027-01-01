//! The program as its user has it (stories 11 to 15): its real sections, `sections::antennas`, on commands
//! that a test runs, or on the session's own threads. It takes `stage` and `screens`.

#![allow(dead_code)] // (each test binary uses some of them)

use std::fs;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use airos_tui::app::link::Starts;
use airos_tui::app::section::Owner;
use airos_tui::sections::antennas::Antennas;
use airos_tui::sections::found::Searches;
use airos_tui::sections::known::Known;
use airos_tui::sections::searching::{Computer, Network};
use airos_tui::ui::panel::WIDTH;
use airos_tui::ui::theme::{Look, Token};
use airos_tui_core_config::port::config::{Config, Flavor};
use airos_tui_core_i18n::port::catalog::tr;
use airos_tui_device_status::port::value::Fields;
use airos_tui_flows::channel::{Connected, End, Snapshot, What};
use airos_tui_flows::look::is_ap;
use airos_tui_flows::prompt::Progress;
use airos_tui_flows::runner::start;
use airos_tui_io::active::ACTIVE_PORTS;
use airos_tui_io::airos::Scheme;
use airos_tui_io::clock::Clock as _;
use airos_tui_io::data::DataDir;
use airos_tui_io::recent::{RECENT_FILE, recent_devices, remember_device};
use ratatui::crossterm::event::KeyCode;
use serde_json::Value;

use crate::screens::{Case, DARK, Drawn};
use crate::stage::{Bench, Flows, Hours, Loop, R, patiently, told, tower};

/// The command line, the environment and the Data folder that the program starts with, and its window.
#[derive(Clone)]
pub struct Line {
    pub user: Option<&'static str>,
    pub scheme: Option<Scheme>,
    /// `AIROS_PASSWORD`.
    pub password: Option<&'static str>,
    pub device: Option<String>,
    /// `--target` and `--ports`.
    pub target: Option<&'static str>,
    pub ports: Vec<u16>,
    /// What the searches ask with.
    pub network: Arc<dyn Network>,
    /// The recent devices, the newest first, each with its user.
    pub recent: Vec<(String, String)>,
    /// `recent.json`, in place of those.
    pub file: Option<&'static str>,
    pub size: (u16, u16),
    pub look: Look,
    pub agent: String,
}

impl Default for Line {
    fn default() -> Self {
        Self {
            user: None,
            scheme: None,
            password: None,
            device: None,
            target: None,
            ports: ACTIVE_PORTS.to_vec(),
            network: Arc::new(Computer),
            recent: Vec::new(),
            file: None,
            size: (98, 30),
            look: DARK,
            agent: "airos-tui/0".to_owned(),
        }
    }
}

impl Line {
    /// With those recent devices.
    pub fn with(recent: &[(&str, &str)]) -> Self {
        let recent = recent.iter();
        Self {
            recent: recent
                .map(|(at, user)| ((*at).to_owned(), (*user).to_owned()))
                .collect(),
            ..Self::default()
        }
    }

    /// In the window and the look of a case.
    #[must_use]
    pub fn of(self, case: &Case) -> Self {
        Self {
            size: case.size,
            look: case.look,
            ..self
        }
    }

    fn owner(&self, data: &DataDir, clock: &Arc<Hours>) -> R<Box<dyn Owner>> {
        for (target, user) in self.recent.iter().rev() {
            remember_device(data, target, user);
        }
        if let Some(file) = self.file {
            told(fs::create_dir_all(data.path()))?;
            told(fs::write(data.path().join(RECENT_FILE), file))?;
        }
        let known = Known::new(
            self.user.map(str::to_owned),
            self.scheme,
            self.password.map(str::to_owned),
            self.agent.as_str(),
            data.clone(),
        );
        let searches = Searches::new(self.target, self.ports.clone(), Arc::clone(&self.network));
        let antennas = Antennas::new(known, searches, self.device.clone(), clock.clone());
        Ok(Box::new(antennas))
    }

    fn bench(
        &self,
        name: &str,
        starts: impl FnOnce(&DataDir) -> Starts,
        clock: &Arc<Hours>,
    ) -> R<Bench> {
        let window = (self.size, self.look);
        Bench::with(name, starts, clock.clone(), window, &|_, data| {
            self.owner(data, clock)
        })
    }

    /// The program, whose commands do what the test tells them.
    pub fn scripted(&self, name: &str) -> R<Loop> {
        let clock = Arc::<Hours>::default();
        clock.pass(1000.0);
        let flows = Flows::new(&clock);
        let bench = self.bench(name, |_| flows.starts(), &clock)?;
        Ok(Loop {
            bench,
            flows,
            clock,
        })
    }

    /// In a session with an antenna of that status, which the list has: the focus is in the panel.
    pub fn session(&self, name: &str, status: &Value, flavor: Flavor) -> R<Loop> {
        let line = Self {
            recent: vec![("192.0.2.1".to_owned(), "ubnt".to_owned())],
            ..self.clone()
        };
        let mut on = line.scripted(name)?;
        on.begins(status, flavor)?;
        Ok(on)
    }

    /// The program where no session's thread can start.
    pub fn with_no_thread(&self, name: &str) -> R<Bench> {
        let starts = |_: &DataDir| -> Starts {
            Box::new(|| Err(std::io::Error::other("made-up lack of threads")))
        };
        self.bench(name, starts, &Arc::default())
    }

    /// The program on the session's own threads.
    pub fn real(&self, name: &str) -> R<On> {
        let (clock, started) = (Arc::<Hours>::default(), Arc::<AtomicUsize>::default());
        clock.pass(1000.0);
        let (its, count) = (Arc::clone(&clock), Arc::clone(&started));
        let starts = move |data: &DataDir| -> Starts {
            let data = data.clone();
            Box::new(move || {
                count.fetch_add(1, Ordering::SeqCst);
                start(data.clone(), its.clone())
            })
        };
        Ok(On {
            bench: self.bench(name, starts, &clock)?,
            clock,
            started,
        })
    }
}

impl Loop {
    /// The session of its `Connect` comes, with that antenna and that first `Snapshot`: Status has the
    /// focus.
    pub fn logs_in(&mut self, to: Connected, first: Snapshot) -> R<()> {
        self.flows.sends(What::Connected(to))?;
        self.flows.sends(What::Snapshot(first))?;
        self.flows.ends(End::Stay)?;
        self.bench
            .until("a session", |bench| bench.app.is_connected())
    }

    /// From the list with no session, connects to its first device, with that status: the focus is in the
    /// panel, on Status, and no command is under way.
    pub fn begins(&mut self, status: &Value, flavor: Flavor) -> R<()> {
        self.bench.turn()?;
        self.bench.press(KeyCode::Enter)?;
        let first = snapshot(status, self.now());
        self.logs_in(antenna(status, flavor), Snapshot { flavor, ..first })?;
        patiently("Status", || {
            self.flows
                .ran()
                .last()
                .is_some_and(|ran| ran == "enter Status")
        })?;
        self.goes_back()
    }

    /// Leaves a section whose command is under way, which ends.
    pub fn goes_back(&mut self) -> R<()> {
        self.bench.press(KeyCode::Esc)?;
        self.flows.ends(End::Stay)
    }

    /// From the panel, disconnects.
    pub fn disconnects(&mut self) -> R<()> {
        let keys = [KeyCode::Esc, KeyCode::Left, KeyCode::Enter];
        self.bench.presses(&keys)?;
        self.flows.ends(End::NotConnected)?;
        self.bench.until_idle()
    }

    /// The command under way says what it does, which the user can stop.
    pub fn goes(&mut self, doing: &str) -> R<()> {
        let doing = tr(doing, &[]);
        self.flows.sends(What::Progress(
            Progress {
                doing,
                done: None,
                stoppable: true,
            },
            None,
        ))?;
        self.bench.turn().map(|_| ())
    }

    pub fn now(&self) -> f64 {
        self.clock.monotonic()
    }

    /// Those seconds go by, and it draws.
    pub fn goes_by(&mut self, seconds: f64) -> R<()> {
        self.clock.pass(seconds);
        self.bench.turn().map(|_| ())
    }

    /// The same, with `tower()`.
    pub fn logs_in_tower(&mut self, first: Snapshot) -> R<()> {
        self.logs_in(tower(), first)
    }
}

/// The program on the session's own threads, on a clock of the test.
pub struct On {
    pub bench: Bench,
    pub clock: Arc<Hours>,
    pub started: Arc<AtomicUsize>,
}

impl On {
    pub fn has(&self, text: &str) -> bool {
        self.bench.shown().has(text)
    }

    /// Turns while the time goes by, until `done`.
    pub fn passes(&mut self, what: &str, mut done: impl FnMut(&Bench) -> bool) -> R<()> {
        let clock = Arc::clone(&self.clock);
        self.bench.until(what, |bench| {
            clock.pass(0.05);
            done(bench)
        })
    }

    /// Those turns, with no time going by.
    pub fn turns(&mut self, turns: usize) -> R<()> {
        for _ in 0..turns {
            self.bench.turn()?;
        }
        Ok(())
    }
}

pub fn fields(status: &Value) -> Fields {
    status.as_object().cloned().unwrap_or_default()
}

/// `tower()`, with that status.
pub fn antenna(status: &Value, flavor: Flavor) -> Connected {
    Connected {
        flavor,
        is_ap: is_ap(&fields(status)).unwrap_or(false),
        ..tower()
    }
}

/// What the bar says at its right, after the address of `tower()`: its signal, or nothing.
pub fn signal(shown: &Drawn) -> String {
    let row = shown.row(0);
    let signal = row.split_once("192.0.2.1").map(|(_, signal)| signal.trim());
    signal.unwrap_or("no antenna").to_owned()
}

/// The names of the panel, with an empty one between two groups; or none, where it is hidden.
pub fn panel(shown: &Drawn) -> Vec<String> {
    let rows = 1..shown.buffer.area.height - 1;
    let rows = rows.take_while(|y| shown.cell(WIDTH, *y).symbol() == "│");
    let mut names: Vec<String> = rows
        .map(|y| shown.span(0, y, WIDTH).trim().to_owned())
        .collect();
    while names.last().is_some_and(String::is_empty) {
        names.pop();
    }
    names.into_iter().skip_while(String::is_empty).collect()
}

/// Its rows, without what is beside them: the ones of a box, between its sides, and those of the content
/// without the panel's.
pub fn in_front(shown: &Drawn) -> Vec<String> {
    let rows = shown.rows().into_iter();
    let its = |row: String| {
        let parts: Vec<&str> = row.split('│').collect();
        let at = match parts.len() {
            1 => 0,
            2 | 3 => 1,
            more => more - 2,
        };
        parts[at].trim().to_owned()
    };
    rows.map(its).collect()
}

/// The content, from its first heading on: its rows but for what is beside them, with no space at their
/// ends.
pub fn content_of(shown: &Drawn) -> Vec<String> {
    let area = shown.buffer.area;
    let Some((x, y)) = shown.find("─ ") else {
        return Vec::new();
    };
    let rows = (y..area.bottom() - 1).map(|y| shown.span(x, y, area.width - x));
    rows.map(|row| row.trim_end().to_owned()).collect()
}

/// What the interface holds of an airOS 8 with that status, asked then, and nothing else to say.
pub fn snapshot(status: &Value, when: f64) -> Snapshot {
    Snapshot {
        status: Arc::new(status.as_object().cloned().unwrap_or_default()),
        when,
        config: Arc::new(Config::new("", Flavor::V8)),
        board: Arc::default(),
        flavor: Flavor::V8,
        full_version: String::new(),
    }
}

/// The antennas of `recent.json`, in their order.
pub fn remembered(data: &DataDir) -> Vec<String> {
    let devices = recent_devices(data).into_iter();
    devices.map(|device| device.target).collect()
}

/// The text of the row with the focus: on the surface's accent, in the content.
pub fn focused(shown: &Drawn) -> String {
    let area = shown.buffer.area;
    let accent = shown.look.color(Token::Accent);
    let row = (1..area.bottom() - 1).find_map(|y| {
        let on = |x: &u16| shown.cell(*x, y).bg == accent;
        let columns: Vec<u16> = (0..area.width).filter(on).collect();
        // (a row of the list, and no button)
        let text = columns
            .iter()
            .map(|x| shown.cell(*x, y).symbol())
            .collect::<String>();
        (columns.len() > 30).then(|| text.trim().to_owned())
    });
    row.unwrap_or_default()
}

/// Whether the rows of the status are muted: by the value of the local signal, wherever it is.
pub fn is_muted(shown: &Drawn, value: &str) -> bool {
    let at = (1..shown.buffer.area.height).find_map(|y| {
        let row = shown.row(y);
        let label = row.contains(&tr("Local signal", &[]));
        let column = row.find(value)?;
        let column = row[..column].chars().count();
        label.then_some((u16::try_from(column).unwrap_or(0), y))
    });
    assert!(at.is_some(), "no {value}: {:#?}", shown.rows());
    let at = at.unwrap_or_default();
    let (muted, ink) = (Token::Muted, Token::Ink);
    let is = |token| shown.is(at, token, Token::Surface);
    assert!(is(muted) != is(ink) || shown.look.color(muted) == shown.look.color(ink));
    is(muted)
}

/// The line that Status says over its data, or none.
pub fn said(shown: &Drawn) -> Option<String> {
    let at = shown.find("! ")?;
    let of_the_data = [Token::Warn, Token::Muted];
    if of_the_data
        .iter()
        .any(|token| shown.is(at, *token, Token::Surface))
    {
        return None; // (a warning of the data)
    }
    assert!(shown.is(at, Token::Bad, Token::Surface));
    let row = shown.span(at.0 + 2, at.1, shown.buffer.area.width - at.0 - 2);
    Some(row.trim().to_owned())
}
