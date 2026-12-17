//! The manual, rendered from `manual/` by the trug-manual module and compiled
//! in through `build.rs`.

use trug_manual::Manual;

/// The manual, built from its compiled-in statics on first use. Without the
/// module (`cargo test`, clippy), build.rs includes an empty file, which is an
/// empty manual.
pub fn get() -> &'static Manual {
    trug_manual::include!()
}
