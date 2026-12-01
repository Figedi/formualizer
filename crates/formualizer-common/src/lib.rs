// This crate keeps `if let ... { if cond { ... } }` nesting in a few places,
// written when the Pyodide wheel built on a nightly without let chains. Allow clippy's collapse-suggestion globally rather than annotating
// each site and risking drift.
#![allow(clippy::collapsible_if)]

pub mod address;
pub mod coord;
pub mod coord_hash;
pub mod date_serial;
pub mod error;
pub mod function;
pub mod grid_address;
pub mod numfmt;
pub mod range;
pub mod value;

pub use address::*;
pub use coord::*;
pub use coord_hash::*;
pub use date_serial::*;
pub use error::*;
pub use function::*;
pub use grid_address::*;
pub use numfmt::*;
pub use range::*;
pub use value::*;

/// Process-wide allocator controls for applications built with the mimalloc feature.
#[cfg(feature = "mimalloc")]
pub mod allocator {
    pub use mimalloc::MiMalloc;

    // mimalloc 2.2.4 mi_option_t. libmimalloc-sys exposes mi_option_set but
    // omits the mi_option_purge_delay enumerator from its Rust bindings.
    const PURGE_DELAY: libmimalloc_sys::mi_option_t = 15;

    /// Retain freed mimalloc pages for reuse until this process exits.
    /// Call before opening the workbook in a dedicated one-shot process
    /// that uses MiMalloc as its global allocator.
    pub fn disable_page_purging() {
        // SAFETY: PURGE_DELAY is a valid mimalloc option and -1 disables purging.
        unsafe { libmimalloc_sys::mi_option_set(PURGE_DELAY, -1) };
    }
}
