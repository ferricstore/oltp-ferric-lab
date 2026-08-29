#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

/// The strongest claim that a run is allowed to support.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum EvidenceClass {
    LocalCorrectness,
    LocalRelativePerformance,
    SingleHostClusterFunctional,
    ExternalRequired,
}

/// The reviewed disposition of one run. A run never accepts a design itself.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Disposition {
    Fail,
    PassLocal,
    Invalid,
    Inconclusive,
}

/// Mutually exclusive terminal outcomes for scheduled logical operations.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct OutcomeCounts {
    pub committed: u64,
    pub conflicted: u64,
    pub rejected: u64,
    pub timed_out: u64,
    pub failed: u64,
}

impl OutcomeCounts {
    #[must_use]
    pub fn terminal_total(self) -> Option<u64> {
        self.committed
            .checked_add(self.conflicted)?
            .checked_add(self.rejected)?
            .checked_add(self.timed_out)?
            .checked_add(self.failed)
    }
}

/// Minimal public-safe summary checked before a run may be reviewed.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RunSummary {
    pub run_id: String,
    pub evidence_class: EvidenceClass,
    pub disposition: Disposition,
    pub scheduled: u64,
    pub outcomes: OutcomeCounts,
    pub safety_violations: u64,
    pub canonical_state_root_verified: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SummaryViolation {
    EmptyRunId,
    NoScheduledOperations,
    OutcomeCountOverflow,
    TerminalCountMismatch,
    PassingRunHasSafetyViolation,
    PassingRunHasUnverifiedStateRoot,
    ExternalRequirementCannotPassLocally,
}

/// Pure validation: no clock, I/O, randomness, mutation, or global state.
pub fn validate_summary(summary: &RunSummary) -> Result<(), Vec<SummaryViolation>> {
    let mut violations = Vec::new();

    if summary.run_id.trim().is_empty() {
        violations.push(SummaryViolation::EmptyRunId);
    }

    if summary.scheduled == 0 {
        violations.push(SummaryViolation::NoScheduledOperations);
    }

    match summary.outcomes.terminal_total() {
        Some(total) if total != summary.scheduled => {
            violations.push(SummaryViolation::TerminalCountMismatch);
        }
        None => violations.push(SummaryViolation::OutcomeCountOverflow),
        Some(_) => {}
    }

    if summary.disposition == Disposition::PassLocal {
        if summary.safety_violations != 0 {
            violations.push(SummaryViolation::PassingRunHasSafetyViolation);
        }
        if !summary.canonical_state_root_verified {
            violations.push(SummaryViolation::PassingRunHasUnverifiedStateRoot);
        }
        if summary.evidence_class == EvidenceClass::ExternalRequired {
            violations.push(SummaryViolation::ExternalRequirementCannotPassLocally);
        }
    }

    if violations.is_empty() {
        Ok(())
    } else {
        Err(violations)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn passing_summary() -> RunSummary {
        RunSummary {
            run_id: "SM-01-seed-42".to_owned(),
            evidence_class: EvidenceClass::LocalCorrectness,
            disposition: Disposition::PassLocal,
            scheduled: 2,
            outcomes: OutcomeCounts {
                committed: 1,
                conflicted: 1,
                ..OutcomeCounts::default()
            },
            safety_violations: 0,
            canonical_state_root_verified: true,
        }
    }

    #[test]
    fn accepts_complete_safe_local_result() {
        assert_eq!(validate_summary(&passing_summary()), Ok(()));
    }

    #[test]
    fn rejects_a_local_pass_without_state_root_proof() {
        let summary = RunSummary {
            canonical_state_root_verified: false,
            ..passing_summary()
        };

        assert_eq!(
            validate_summary(&summary),
            Err(vec![SummaryViolation::PassingRunHasUnverifiedStateRoot])
        );
    }

    #[test]
    fn serialization_uses_stable_public_labels() {
        let json = serde_json::to_value(passing_summary()).expect("test fixture serializes");

        assert_eq!(json["evidence_class"], "local-correctness");
        assert_eq!(json["disposition"], "pass-local");
    }

    proptest! {
        #[test]
        fn exact_terminal_totals_validate(
            committed in 0_u16..1000,
            conflicted in 0_u16..1000,
            rejected in 0_u16..1000,
            timed_out in 0_u16..1000,
            failed in 0_u16..1000,
        ) {
            let outcomes = OutcomeCounts {
                committed: u64::from(committed),
                conflicted: u64::from(conflicted),
                rejected: u64::from(rejected),
                timed_out: u64::from(timed_out),
                failed: u64::from(failed),
            };
            let scheduled = outcomes.terminal_total().expect("bounded values do not overflow");
            prop_assume!(scheduled > 0);

            let summary = RunSummary {
                scheduled,
                outcomes,
                ..passing_summary()
            };

            prop_assert_eq!(validate_summary(&summary), Ok(()));
        }
    }
}
