//! airos-tui-flows: what `airos-tui` does with an antenna, with no screen (E03; AD-47 to AD-53).
//!
//! - `session`, the `Session`: a connection to one antenna, what it holds (C16) and the password
//!   asked again (AD-49); `connect` opens it, `notices` tells what the antenna has to say then, and
//!   `settings` is what the web's tools were given.
//! - `prompt`, what a flow may ask (C17), whoever answers it; `fields`, the checks of what is typed.
//! - `channel`, what crosses between the interface and the session's thread (C19), with `live`, the
//!   readings (C18); on both, `asking`, the `Prompt` that sends each question as an event and waits
//!   for its answer (AD-51).
//!
//! No two modules import each other, nor more of them in a circle: `airos-tui`'s `tests/modules.rs`
//! checks it.

#![forbid(unsafe_code)]
#![deny(clippy::too_many_lines)]

pub mod asking;
pub mod channel;
mod connect;
pub mod fields;
pub mod live;
mod notices;
pub mod prompt;
pub mod session;
pub mod settings;
