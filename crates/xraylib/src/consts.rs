//! Shell, emission-line, and Coster–Kronig transition identifier constants
//! (all `i32`, matching the wrapper function parameters).
//!
//! This module exposes the finite, human-named identifier groups: all atomic
//! shells, all Coster–Kronig transitions, and the Siegbahn line groups and
//! single-line aliases. The full IUPAC line table (`KL3_LINE`, …), Auger
//! transitions (`*_AUGER`), and NIST/radionuclide table indices are available
//! directly from the re-exported [`xraylib_sys`](crate::sys) crate.

use crate::sys;

/// Re-export every constant and raw binding from the `-sys` crate as an escape
/// hatch for identifiers not surfaced individually here.
pub use crate::sys as ffi;

macro_rules! reexport {
    ($( $(#[$doc:meta])* $name:ident ),* $(,)?) => {
        $(
            $(#[$doc])*
            pub const $name: i32 = sys::$name;
        )*
    };
}

// --- Shells ----------------------------------------------------------------
reexport! {
    K_SHELL, L1_SHELL, L2_SHELL, L3_SHELL,
    M1_SHELL, M2_SHELL, M3_SHELL, M4_SHELL, M5_SHELL,
    N1_SHELL, N2_SHELL, N3_SHELL, N4_SHELL, N5_SHELL, N6_SHELL, N7_SHELL,
    O1_SHELL, O2_SHELL, O3_SHELL, O4_SHELL, O5_SHELL, O6_SHELL, O7_SHELL,
    P1_SHELL, P2_SHELL, P3_SHELL, P4_SHELL, P5_SHELL,
    Q1_SHELL, Q2_SHELL, Q3_SHELL,
}

// --- Coster–Kronig transitions ---------------------------------------------
reexport! {
    FL12_TRANS, FL13_TRANS, FLP13_TRANS, FL23_TRANS,
    FM12_TRANS, FM13_TRANS, FM14_TRANS, FM15_TRANS,
    FM23_TRANS, FM24_TRANS, FM25_TRANS,
    FM34_TRANS, FM35_TRANS, FM45_TRANS,
}

// --- Siegbahn line groups (usage discouraged; macro-line groups) -----------
reexport! {
    KA_LINE, KB_LINE, LA_LINE, LB_LINE,
}

// --- Siegbahn single-line aliases (map to IUPAC lines) ---------------------
reexport! {
    /// Kα1.
    KA1_LINE,
    /// Kα2.
    KA2_LINE,
    KA3_LINE,
    /// Kβ1.
    KB1_LINE,
    KB2_LINE, KB3_LINE, KB4_LINE, KB5_LINE,
    /// Lα1.
    LA1_LINE,
    LA2_LINE,
    /// Lβ1.
    LB1_LINE,
    LB2_LINE, LB3_LINE, LB4_LINE, LB5_LINE, LB6_LINE, LB7_LINE,
    LB9_LINE, LB10_LINE, LB15_LINE, LB17_LINE,
    LG1_LINE, LG2_LINE, LG3_LINE, LG4_LINE, LG5_LINE, LG6_LINE, LG8_LINE,
    LE_LINE, LL_LINE, LS_LINE, LT_LINE, LU_LINE, LV_LINE,
    /// Mα1.
    MA1_LINE,
    MA2_LINE, MB_LINE, MG_LINE,
}
