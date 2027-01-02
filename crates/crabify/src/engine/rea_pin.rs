//! The rea version pin: the only place in the crate that names it (spec §3.1).

/// The rea version crabify is developed and tested against.
pub const REA_PIN: &str = "7.0.0";

/// The lower bound of the supported rea range, inclusive.
pub const REA_MIN_INCLUSIVE: &str = "7.0.0";

/// The upper bound of the supported rea range, exclusive.
pub const REA_MAX_EXCLUSIVE: &str = "8.0.0";
