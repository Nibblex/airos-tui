//! What a run knows for connecting (E03-REQ-97.7, 99.8, 99.11, 109 to 109.3, 114 to 114.4): its command
//! line, `AIROS_PASSWORD` and what happened since. The list and who gives the sections share it, and only
//! it makes a `Connect`. What is typed for an address stays in its flow.
//!
//! It holds a password: it has no `Debug` (INV-4).

use airos_tui_flows::channel::Connect;
use airos_tui_io::airos::Scheme;
use airos_tui_io::data::DataDir;

/// Who logs in where nobody says it: airOS's own.
const DEFAULT_USER: &str = "ubnt";

/// The row of the list that something started from, by what it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Way {
    /// A recent device, by its address.
    Recent(String),
    /// One that a search found, by its place among them.
    Found(usize),
    Another,
    Program,
}

pub struct Known {
    /// `--user`.
    user: Option<String>,
    /// `--http` or `--https`.
    scheme: Option<Scheme>,
    /// `AIROS_PASSWORD`, also an empty one.
    password: Option<String>,
    /// Whether an antenna refused it since the last session.
    refused: bool,
    /// The user of the last session.
    last_user: Option<String>,
    /// The last address tried.
    tried: Option<String>,
    /// Where the last connection started, or what is open: none with `DEVICE`, and after a session.
    pub way: Option<Way>,
    user_agent: String,
    pub data: DataDir,
}

impl Known {
    pub fn new(
        user: Option<String>,
        scheme: Option<Scheme>,
        password: Option<String>,
        user_agent: impl Into<String>,
        data: DataDir,
    ) -> Self {
        Self {
            user,
            scheme,
            password,
            refused: false,
            last_user: None,
            tried: None,
            way: None,
            user_agent: user_agent.into(),
            data,
        }
    }

    /// Who logs in to an antenna whose user is `theirs`: `--user` first (E03-REQ-109.1).
    pub fn user_for(&self, theirs: Option<&str>) -> Option<String> {
        let theirs = theirs.filter(|user| !user.is_empty());
        self.user.clone().or_else(|| theirs.map(str::to_owned))
    }

    /// Whether the next connection starts with `AIROS_PASSWORD` (E03-REQ-114.3).
    pub fn has_password(&self) -> bool {
        self.password.is_some() && !self.refused
    }

    /// What the program says that it is to a web.
    pub fn user_agent(&self) -> &str {
        &self.user_agent
    }

    /// The last address tried, if there is one.
    pub fn tried(&self) -> Option<&str> {
        self.tried.as_deref()
    }

    /// What connecting to `target` takes, whose user is `theirs`, if it is known.
    pub fn connect(&mut self, target: &str, theirs: Option<&str>) -> Connect {
        self.tried = Some(target.to_owned());
        let suggested = self.last_user.as_deref().unwrap_or(DEFAULT_USER);
        Connect {
            target: target.to_owned(),
            user: self.user_for(theirs),
            password: self.password.clone().filter(|_| !self.refused),
            suggested: suggested.to_owned(),
            scheme: self.scheme,
            user_agent: self.user_agent.clone(),
            data: self.data.clone(),
        }
    }

    /// There is a session, of `user`.
    pub fn connected(&mut self, user: &str) {
        self.last_user = Some(user.to_owned()).filter(|user| !user.is_empty());
        self.refused = false;
        self.way = None;
    }

    /// An antenna refused `AIROS_PASSWORD`.
    pub fn refused(&mut self) {
        self.refused = true;
    }

    /// The user of the last session.
    pub fn last_user(&self) -> Option<String> {
        self.last_user.clone()
    }
}
