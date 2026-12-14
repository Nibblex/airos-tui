//! `airos-tui-simulator`: the airOS antenna simulator of airos-tui's tests (AD-19), whose code
//! is `airos-tui-sim`'s.

#![forbid(unsafe_code)]

fn main() -> std::process::ExitCode {
    airos_tui_sim::cli::main()
}
