use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{
    BOUND_PROBE_PREFIX, BoundQuestion, Containment, Observation, ProbeAnswer, ProjectionError,
    ProjectionOracle, Target, bound_probe_source, build,
};

/// A compiler-owned, exclusively leased cache for one exact proof graph and role.
/// Keys must identify equivalent, non-expanding assertions in a closed scope.
pub trait BoundStore {
    fn key(&self, question: &BoundQuestion) -> Option<String>;
    fn load(&self) -> Option<BoundSnapshot>;
    fn publish(&self, snapshot: &BoundSnapshot);
}

/// Only the dependency witness and decisive bits travel between workspaces.
#[derive(Deserialize, Serialize)]
pub struct BoundSnapshot {
    inputs: [u8; 32],
    answers: BTreeMap<String, bool>,
}

// One bounded working set per context, not a log of every specialisation.
const MAX_ANSWERS: usize = 4096;

impl BoundSnapshot {
    fn record(&mut self, keys: BTreeMap<String, usize>, answers: &[ProbeAnswer]) -> bool {
        let before = self.answers.len();
        for (key, index) in keys {
            if self.answers.len() >= MAX_ANSWERS {
                break;
            }
            if let ProbeAnswer::Yes | ProbeAnswer::No = &answers[index] {
                self.answers.insert(key, answers[index] == ProbeAnswer::Yes);
            }
        }
        self.answers.len() != before
    }
}

enum Source {
    Compile,
    Candidate,
    Same(usize),
}

impl ProjectionOracle<'_> {
    pub(super) fn observe_bounds(
        &self,
        missing: &[(String, &BoundQuestion)],
    ) -> Result<(Vec<ProbeAnswer>, usize), ProjectionError> {
        let store = self
            .lease
            .as_ref()
            .filter(|_| {
                self.containment == Containment::Enforced
                    && self.package_id.is_none()
                    && self.proof_lease.is_some()
            })
            .and_then(|(_, lease)| lease.shared_bounds(&self.cache_identity, self.cache_file));
        let Some(store) = store else {
            let (answers, _) = self.compile_bounds(
                &self.acquire_build()?,
                missing.iter().map(|(_, q)| *q),
                false,
            )?;
            return Ok((answers, missing.len()));
        };
        let saved = store.load();
        let mut keys = BTreeMap::new();
        let mut order = Vec::with_capacity(missing.len());
        let mut pending = Vec::new();
        let mut candidates = Vec::new();
        for (_, question) in missing {
            if let Some(key) = store.key(question) {
                if let Some(&index) = keys.get(&key) {
                    order.push(Source::Same(index));
                    continue;
                }
                let previous = saved.as_ref().and_then(|s| s.answers.get(&key));
                keys.insert(key, order.len());
                if let Some(&yes) = previous {
                    candidates.push((*question, yes));
                    order.push(Source::Candidate);
                    continue;
                }
            }
            order.push(Source::Compile);
            pending.push(*question);
        }
        // Check all real misses first. Even an all-candidate request must have
        // Cargo check the current library inputs. A dependency can embed its
        // OUT_DIR in metadata, so switching lanes between checks would look
        // like an input change even if both builds were correct.
        let build = self.acquire_build()?;
        let mut count = pending.len();
        let (fresh, inputs) = self.compile_bounds(&build, pending.into_iter(), !keys.is_empty())?;
        let mut fresh = fresh.into_iter();
        let mut matching = saved.filter(|s| Some(s.inputs) == inputs);
        let mut verified = if matching.is_some() || candidates.is_empty() {
            candidates
                .into_iter()
                .map(|(_, yes)| {
                    if yes {
                        ProbeAnswer::Yes
                    } else {
                        ProbeAnswer::No
                    }
                })
                .collect::<Vec<_>>()
        } else {
            count += candidates.len();
            let (retry, actual) = self.compile_bounds(
                &build,
                candidates.into_iter().map(|(q, _)| q),
                inputs.is_some(),
            )?;
            if actual != inputs {
                return Err(ProjectionError {
                    message:
                        "Rust dependency inputs changed during bound verification; retry resolution"
                            .to_owned(),
                });
            }
            retry
        }
        .into_iter();
        drop(build);
        let mut answers: Vec<ProbeAnswer> = Vec::with_capacity(order.len());
        for source in order {
            answers.push(match source {
                Source::Compile => fresh.next().expect("one result per submitted bound"),
                Source::Candidate => verified.next().expect("one result per verified bound"),
                Source::Same(index) => answers[index].clone(),
            });
        }
        if let Some(inputs) = inputs {
            let snapshot = matching.get_or_insert_with(|| BoundSnapshot {
                inputs,
                answers: BTreeMap::new(),
            });
            if snapshot.record(keys, &answers) {
                store.publish(snapshot);
            }
        }
        Ok((answers, count))
    }

    fn compile_bounds<'q>(
        &self,
        build: &build::ProbeBuild,
        questions: impl Iterator<Item = &'q BoundQuestion>,
        capture: bool,
    ) -> Result<(Vec<ProbeAnswer>, Option<[u8; 32]>), ProjectionError> {
        let bin_directory = build::sources(self.workspace)?;
        let mut names = BTreeMap::new();
        for (index, question) in questions.enumerate() {
            let name = format!("{BOUND_PROBE_PREFIX}{index}");
            let (source, assertion) = bound_probe_source(question);
            build::write_source(&bin_directory, &name, &source)?;
            names.insert(
                name,
                Target {
                    bound_assertion: Some(assertion),
                    ..Target::call(index)
                },
            );
        }
        let (answers, inputs) = self.check_probes(build, self.package_id, &names, capture)?;
        Ok((
            answers.into_iter().map(Observation::answer).collect(),
            inputs,
        ))
    }
}
