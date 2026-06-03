//! Kernel-entry FP-environment helper (ARCHITECTURE §4, LEARNINGS L02, NF-1).
//!
//! At every `step()` entry the kernel must **SET** round-to-nearest-even (RNE) — not merely assert
//! it — and **ASSERT** that flush-to-zero (FTZ) and denormals-are-zero (DAZ) are OFF. The control
//! word (MXCSR on x86-64) is **per-thread**, which is why this is robust only because the kernel
//! runs on its own dedicated FP-owning thread (the edge spawns it — ARCHITECTURE §3.9 / §4).
//!
//! [`enter_kernel_fp_env`] returns an [`FpGuard`] that **restores the previous control word on
//! drop**, so a single `step()` invocation cannot leak rounding-mode changes to whatever else (in
//! tests) shares the thread. Failures are **values, never panics** (NF-7): a detected FTZ/DAZ
//! violation is reported through [`FpGuard::status`] as an [`FpEnvError`].
//!
//! ## The `unsafe` carve-out (why the crate is `deny`, not `forbid`, for unsafe)
//!
//! Reading/writing MXCSR needs raw access. The std intrinsics `_mm_getcsr`/`_mm_setcsr` are
//! **deprecated** (they would trip `clippy -D warnings`), so we use `core::arch::asm!`
//! (`stmxcsr`/`ldmxcsr`), which is `unsafe`. A crate-level `#![forbid(unsafe_code)]` could NOT be
//! locally relaxed (forbid outranks allow), so `lib.rs` uses `#![deny(unsafe_code)]` instead and
//! the ONE `unsafe` block lives in the [`arch`] submodule below under a scoped
//! `#[allow(unsafe_code)]` with this justification. Every other module in the crate still gets the
//! crate-level `deny`, so no stray `unsafe` can appear outside [`arch`]. The asm only touches a
//! 4-byte stack slot and a u32 register; it has no memory effects beyond MXCSR.
//!
//! On non-x86-64 targets the control word is not portably accessible from std without `libc`/asm
//! we will not assume; [`arch`] then provides a documented degraded path that reports
//! [`FpEnvError::Unsupported`] and performs no mutation. This crate is built/tested on x86-64
//! (the pinned `x86-64-v2` baseline — ARCHITECTURE §4), so the real path is exercised here.

/// The state of the FP control word as observed at kernel entry (after RNE was set).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FpEnvError {
    /// Flush-to-zero (FTZ, MXCSR bit 15) was found ON — denormal results would be flushed,
    /// breaking bit-determinism (NF-1). The kernel must not run under FTZ.
    FtzEnabled,
    /// Denormals-are-zero (DAZ, MXCSR bit 6) was found ON — denormal inputs would be zeroed.
    DazEnabled,
    /// Both FTZ and DAZ were ON.
    FtzAndDazEnabled,
    /// The control word is not accessible on this target (non-x86-64 std build). RNE was NOT set
    /// and FTZ/DAZ could not be asserted; the caller must arrange determinism another way.
    Unsupported,
}

/// RAII guard for the kernel FP environment.
///
/// Construct via [`enter_kernel_fp_env`]. While alive it holds the control word the kernel runs
/// under (RNE set); on `Drop` it restores the control word that was present before entry, so the
/// rounding mode does not leak to the rest of the (test/host) thread. Inspect [`FpGuard::status`]
/// for an [`FpEnvError`] — a violation is a returned value, never a panic.
#[derive(Debug)]
pub struct FpGuard {
    /// The control word present BEFORE entry, restored on drop. `None` on an unsupported target.
    prev: Option<u32>,
    /// `Ok(())` if RNE was set and FTZ/DAZ were both off; otherwise the detected violation.
    status: Result<(), FpEnvError>,
}

impl FpGuard {
    /// The kernel-entry FP-env status: `Ok(())` iff RNE is set and FTZ/DAZ are both OFF, else the
    /// detected [`FpEnvError`]. The kernel host should treat an `Err` as a determinism fault.
    ///
    /// # Errors
    /// Returns the detected [`FpEnvError`] (FTZ/DAZ enabled, or `Unsupported` on a non-x86-64 std
    /// target where the control word could not be set/read).
    pub fn status(&self) -> Result<(), FpEnvError> {
        self.status
    }

    /// `true` iff the FP environment is correct for the deterministic kernel (RNE + no FTZ/DAZ).
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.status.is_ok()
    }
}

impl Drop for FpGuard {
    fn drop(&mut self) {
        if let Some(prev) = self.prev {
            arch::set_mxcsr(prev);
        }
    }
}

/// Enter the kernel FP environment (ARCHITECTURE §4): **set** round-to-nearest-even and **assert**
/// FTZ/DAZ are off, returning an [`FpGuard`] that restores the prior control word on drop.
///
/// Behavior:
/// 1. Read the current control word.
/// 2. Write back a copy with the rounding-control field forced to RNE (`00`), leaving FTZ/DAZ and
///    the exception-mask bits untouched (we set RNE, we do not clobber masks).
/// 3. Re-read and check FTZ (bit 15) and DAZ (bit 6); record any violation in the guard's status.
///
/// No panic (NF-7): a violation is reported via [`FpGuard::status`]. On a target without MXCSR
/// access the guard reports [`FpEnvError::Unsupported`] and performs no mutation.
#[must_use]
pub fn enter_kernel_fp_env() -> FpGuard {
    let Some(prev) = arch::get_mxcsr() else {
        return FpGuard {
            prev: None,
            status: Err(FpEnvError::Unsupported),
        };
    };

    // Force rounding-control to RNE (bits 13..=14 = 00); preserve every other bit.
    let rne = prev & !arch::MXCSR_RC_MASK;
    arch::set_mxcsr(rne);

    // Re-read and assert FTZ/DAZ are off.
    let now = arch::get_mxcsr().unwrap_or(rne);
    let ftz = (now & arch::MXCSR_FTZ) != 0;
    let daz = (now & arch::MXCSR_DAZ) != 0;
    let status = match (ftz, daz) {
        (false, false) => Ok(()),
        (true, false) => Err(FpEnvError::FtzEnabled),
        (false, true) => Err(FpEnvError::DazEnabled),
        (true, true) => Err(FpEnvError::FtzAndDazEnabled),
    };

    FpGuard {
        prev: Some(prev),
        status,
    }
}

/// Architecture-specific MXCSR access — the ONLY place `unsafe` is permitted in this crate.
///
/// The crate is `#![deny(unsafe_code)]` (not `forbid`, so this single scoped `#[allow]` compiles);
/// every other module inherits the deny. The asm reads/writes the 32-bit MXCSR via `stmxcsr` /
/// `ldmxcsr` through a 4-byte stack slot — no other memory effects.
#[allow(unsafe_code)]
pub(crate) mod arch {
    /// Rounding-control field mask (MXCSR bits 13..=14). `00` = round-to-nearest-even.
    pub(crate) const MXCSR_RC_MASK: u32 = 0b11 << 13;
    /// Flush-to-zero bit (MXCSR bit 15).
    pub(crate) const MXCSR_FTZ: u32 = 1 << 15;
    /// Denormals-are-zero bit (MXCSR bit 6).
    pub(crate) const MXCSR_DAZ: u32 = 1 << 6;

    /// Read MXCSR. Returns `None` on a target without MXCSR (then the caller degrades to
    /// `Unsupported`). The `Option` is uniform across architectures; the x86-64 arm always
    /// returns `Some`, the fallback arm always `None`.
    #[cfg(target_arch = "x86_64")]
    #[must_use]
    #[allow(clippy::unnecessary_wraps)]
    pub(crate) fn get_mxcsr() -> Option<u32> {
        let mut csr: u32 = 0;
        // SAFETY: `stmxcsr` writes the 4-byte MXCSR into the provided memory operand. `csr` is a
        // live, properly-aligned 4-byte stack local; the asm has no other effects (no flags, no
        // memory clobber beyond the operand). `core::arch::asm!` is available on stable x86-64.
        unsafe {
            core::arch::asm!(
                "stmxcsr [{ptr}]",
                ptr = in(reg) core::ptr::addr_of_mut!(csr),
                options(nostack, preserves_flags),
            );
        }
        Some(csr)
    }

    /// Write MXCSR. No-op return on a target without MXCSR.
    #[cfg(target_arch = "x86_64")]
    pub(crate) fn set_mxcsr(csr: u32) {
        // SAFETY: `ldmxcsr` loads the 4-byte MXCSR from the provided memory operand. `csr` is a
        // live, properly-aligned 4-byte stack local read by the asm; no other effects. Writing a
        // value previously read from MXCSR (or that value with only the RC field cleared) cannot
        // set a reserved bit. `core::arch::asm!` is available on stable x86-64.
        unsafe {
            core::arch::asm!(
                "ldmxcsr [{ptr}]",
                ptr = in(reg) core::ptr::addr_of!(csr),
                options(nostack, preserves_flags, readonly),
            );
        }
    }

    /// Non-x86-64 fallback: MXCSR is not portably reachable from std here.
    #[cfg(not(target_arch = "x86_64"))]
    #[must_use]
    pub(crate) fn get_mxcsr() -> Option<u32> {
        None
    }

    /// Non-x86-64 fallback: no control word to write.
    #[cfg(not(target_arch = "x86_64"))]
    pub(crate) fn set_mxcsr(_csr: u32) {}
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn enter_sets_rne_and_passes_under_default_env() {
        // Under the default per-thread FP env (RC=RNE, FTZ=0, DAZ=0) entry must report Ok.
        let guard = enter_kernel_fp_env();
        #[cfg(target_arch = "x86_64")]
        {
            assert!(
                guard.is_ok(),
                "default env should be clean: {:?}",
                guard.status()
            );
            // After entry the RC field must be 00 (RNE).
            let now = arch::get_mxcsr().expect("x86_64 has MXCSR");
            assert_eq!(
                now & arch::MXCSR_RC_MASK,
                0,
                "rounding control must be RNE after entry"
            );
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            assert_eq!(guard.status(), Err(FpEnvError::Unsupported));
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn entry_forces_rne_even_if_rounding_was_toward_zero() {
        // Set a non-RNE rounding mode (round-toward-zero = RC bits 11), then enter: entry must
        // force RC back to 00 and report Ok (FTZ/DAZ still off). Restore on guard drop.
        let original = arch::get_mxcsr().expect("mxcsr");
        let toward_zero = (original & !arch::MXCSR_RC_MASK) | (0b11 << 13);
        arch::set_mxcsr(toward_zero);
        {
            let guard = enter_kernel_fp_env();
            assert!(guard.is_ok());
            let now = arch::get_mxcsr().expect("mxcsr");
            assert_eq!(now & arch::MXCSR_RC_MASK, 0, "entry must set RNE");
        } // guard drop restores `toward_zero`
        assert_eq!(
            arch::get_mxcsr().expect("mxcsr") & arch::MXCSR_RC_MASK,
            0b11 << 13,
            "drop must restore the prior rounding mode"
        );
        // Clean up so we don't leak the rounding mode to other tests on this thread.
        arch::set_mxcsr(original);
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn detects_ftz_violation() {
        // Turn FTZ on, enter, and confirm the violation is REPORTED (not panicked). Restore after.
        let original = arch::get_mxcsr().expect("mxcsr");
        arch::set_mxcsr(original | arch::MXCSR_FTZ);
        {
            let guard = enter_kernel_fp_env();
            assert_eq!(guard.status(), Err(FpEnvError::FtzEnabled));
        }
        // The guard restored the FTZ-on word on drop; clear it explicitly for thread hygiene.
        arch::set_mxcsr(original);
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn detects_daz_violation() {
        let original = arch::get_mxcsr().expect("mxcsr");
        arch::set_mxcsr(original | arch::MXCSR_DAZ);
        {
            let guard = enter_kernel_fp_env();
            assert_eq!(guard.status(), Err(FpEnvError::DazEnabled));
        }
        arch::set_mxcsr(original);
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn detects_combined_ftz_daz_violation() {
        let original = arch::get_mxcsr().expect("mxcsr");
        arch::set_mxcsr(original | arch::MXCSR_FTZ | arch::MXCSR_DAZ);
        {
            let guard = enter_kernel_fp_env();
            assert_eq!(guard.status(), Err(FpEnvError::FtzAndDazEnabled));
        }
        arch::set_mxcsr(original);
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn guard_restores_prior_control_word_exactly() {
        // Round-trip: a fully restored control word must be bit-identical to the original.
        let original = arch::get_mxcsr().expect("mxcsr");
        {
            let _guard = enter_kernel_fp_env();
        }
        assert_eq!(arch::get_mxcsr().expect("mxcsr"), original);
    }
}
