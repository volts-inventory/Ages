//! `StepError` — failures as returned values (ARCHITECTURE §3.8, SPEC NF-7).
//!
//! The pure kernel NEVER panics, logs, or `eprintln`s inside an engine; every failure is a value
//! returned up to the edge, which renders it as a `RunAborted` (see [`super::event::AbortCause`]).
//! This enum is FROZEN per ARCHITECTURE §3.8.

use ages_conserve::{ArmId, Invariant};

/// A failure produced by the pure step kernel, returned (never panicked) up to the edge (NF-7).
///
/// FROZEN (ARCHITECTURE §3.8). Carries enough to render a `RunAborted` cause and to diagnose.
#[derive(Clone, PartialEq, Debug)]
pub enum StepError {
    /// A committed transition's conservation closure exceeded tolerance (NF-2). The run FAILS —
    /// the kernel never clamps or rescales. Carries the offending invariant, the measured residual,
    /// and the tolerance it breached.
    ConservationResidual {
        /// The invariant whose global sum failed to close.
        inv: Invariant,
        /// The measured `|Σ_after − Σ_before|`.
        residual: f64,
        /// The `ε_tol` it exceeded (`ε · log2(N_cells) · Σ|arms|`).
        tol: f64,
    },
    /// The scheduler reached the step-floor and the proposed fluxes were STILL inadmissible
    /// (a reservoir would go negative). Carries the arm that could not be kept non-negative
    /// (AC-P1-02).
    AdmissibilityExhausted {
        /// The arm that remained inadmissible at the step-floor.
        arm: ArmId,
    },
    /// A schema/version mismatch detected at run-determining input boundaries.
    Schema(SchemaError),
}

/// A schema/version mismatch surfaced as a [`StepError::Schema`].
///
/// PROVISIONAL payload: the concrete mismatch set grows as new schema axes are wired; the variant
/// existing on `StepError` is FROZEN (ARCHITECTURE §3.8).
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum SchemaError {
    /// The header's `header_schema_version` is not one this build understands.
    UnsupportedHeaderSchema {
        /// The version found in the header.
        found: u16,
    },
    /// The constants table's `constants_schema_version` is not one this build understands.
    UnsupportedConstantsSchema {
        /// The version found in the constants table.
        found: u16,
    },
}

#[cfg(test)]
mod tests {
    use super::*;
    use ages_conserve::{ArmId, Invariant};

    #[test]
    fn step_error_carries_conservation_residual_fields() {
        let e = StepError::ConservationResidual {
            inv: Invariant::Carbon,
            residual: 1.0e-6,
            tol: 1.0e-9,
        };
        // The variant round-trips through Clone/PartialEq (it is a returned value, NF-7).
        assert_eq!(e.clone(), e);
        assert!(matches!(
            e,
            StepError::ConservationResidual {
                inv: Invariant::Carbon,
                ..
            }
        ));
    }

    #[test]
    fn step_error_carries_the_inadmissible_arm() {
        let arm = ArmId::reservoir(Invariant::Population, 3);
        let e = StepError::AdmissibilityExhausted { arm };
        assert_eq!(e, StepError::AdmissibilityExhausted { arm });
    }

    #[test]
    fn step_error_schema_variant_wraps_a_schema_error() {
        let e = StepError::Schema(SchemaError::UnsupportedHeaderSchema { found: 99 });
        assert_eq!(
            e,
            StepError::Schema(SchemaError::UnsupportedHeaderSchema { found: 99 })
        );
        assert_ne!(
            SchemaError::UnsupportedHeaderSchema { found: 1 },
            SchemaError::UnsupportedConstantsSchema { found: 1 }
        );
    }
}
