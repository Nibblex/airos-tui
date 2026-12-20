//! A request and its entry in the debug log: what the client of an antenna and the active search
//! both do with `http`. Each says the address that the entry has, and words a failure in its way.

use std::time::Instant;

use crate::debug::{self, Exchange, Outcome};
use crate::http::{self, Answer, Failure, Request};

/// Sends that request and, with `--debug`, writes it in the log with what came of it. `url` is its
/// address there, and `told` gives the words for a failure, or none for one that is not logged.
pub fn send(
    request: Request<'_>,
    url: &str,
    told: impl FnOnce(&Failure) -> Option<String>,
) -> Result<Answer, Failure> {
    let (method, headers) = (request.method.as_str(), request.headers);
    let body = request.body.unwrap_or_default();
    let started = Instant::now();
    let answer = http::request(request);
    let seconds = started.elapsed().as_secs_f64();
    if !debug::debugging() {
        return answer;
    }
    let words;
    let outcome = match &answer {
        Ok(answer) => Outcome::Answer {
            status: answer.status,
            headers: &answer.headers,
            data: &answer.body,
            size: None,
        },
        Err(failure) => {
            let Some(said) = told(failure) else {
                return answer;
            };
            words = said;
            Outcome::Failed(&words)
        }
    };
    debug::request(&Exchange {
        method,
        url,
        headers,
        body,
        seconds,
        outcome,
    });
    answer
}
