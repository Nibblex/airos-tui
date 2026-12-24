//! The cases that both programs answer, and the lines of the Python's module that they run.

use std::collections::BTreeMap;

use serde_json::Value;

use crate::python::{attempt, command, left_out, run};
use crate::recording::missed;

/// Some cases with the Python's answers, and the lines that they left without running.
pub struct Live {
    pub cases: Vec<Value>,
    pub answers: Vec<Value>,
    left: Option<BTreeMap<u64, String>>,
}

impl Live {
    /// `script` reads the cases, and says an answer for each. Meanwhile the lines of its module that
    /// the recording of `unit`, its folder, does not run are watched.
    pub fn new(unit: &str, script: &str, cases: Vec<Value>) -> Self {
        let script = format!("never_ran = watched(*next(lines()))\n{script}\nsay(never_ran())\n");
        let inputs = [&[missed(unit)], cases.as_slice()].concat();
        let mut answers = run(command(&script), &inputs).expect("what python3 answers");
        let left = answers.pop().expect("the lines that never ran");
        let line = |line: &Value| {
            let text = line[1].as_str().expect("a line's text").to_owned();
            (line[0].as_u64().expect("a line's number"), text)
        };
        assert_eq!(answers.len(), cases.len(), "an answer for each case");
        Self {
            left: left.as_array().map(|left| left.iter().map(line).collect()),
            answers,
            cases,
        }
    }

    /// Compares each answer, an `attempt`, with the port's, and gives them back beside their cases.
    pub fn same(
        &self,
        answer: impl Fn(&Value) -> Result<Value, String>,
    ) -> impl Iterator<Item = (&Value, &Value)> {
        for (case, python) in self.cases.iter().zip(&self.answers) {
            // (as text: a JSON object compares its keys in any order)
            let rust = attempt(answer(case)).to_string();
            assert_eq!(rust, python.to_string(), "{case}");
        }
        self.cases.iter().zip(&self.answers)
    }

    /// Compares each step of each case with the port's, both up to one that fails. An error of both is
    /// the same whatever each one says, as the maintainer decided. How many cases went on to their
    /// end, and how many failed.
    pub fn same_steps(&self, answers: impl Fn(&Value) -> Vec<Value>) -> (usize, usize) {
        let (mut whole, mut failed) = (0, 0);
        for (case, python) in self.cases.iter().zip(&self.answers) {
            let (rust, python) = (answers(case), python.as_array().expect("the answers"));
            for (i, (rust, python)) in rust.iter().zip(python).enumerate() {
                let both_failed = rust[0] == "error" && python[0] == "error";
                assert!(
                    both_failed || rust == python,
                    "step {i} of {case}:\n{rust}\nis not\n{python}"
                );
            }
            assert_eq!(rust.len(), python.len(), "the steps of {case}");
            if rust.last().is_some_and(|last| last[0] == "error") {
                failed += 1;
            } else {
                whole += 1;
            }
        }
        (whole, failed)
    }
}

/// Every line that the recording does not run is run by some of `lives`, but `never`: the texts, in
/// their order, of those that no case can reach, as their test explains.
pub fn every_line_runs(lives: &[&Live], never: &[&str]) {
    let left = lives.iter().map(|live| live.left.clone());
    let left = left.reduce(|all, some| {
        let (mut all, some) = (all?, some?);
        // (by their numbers: two lines may have the same text)
        all.retain(|line, _| some.contains_key(line));
        Some(all)
    });
    let Some(left) = left.flatten() else {
        left_out("the lines that the cases run, which only Python 3.12 on can count");
        return;
    };
    let texts: Vec<&str> = left.values().map(String::as_str).collect();
    assert_eq!(texts, never, "lines of the module that never ran: {left:?}");
}
