//! Generated MAVLink dialect definitions.
//!
//! These bindings are generated from XML definitions at
//! compile time using `mavlink-bindgen`.

#[doc(hidden)]
mod generated {
    //! Automatically generated MAVLink dialect bindings.

    include!(concat!(env!("OUT_DIR"), "/mod.rs"));
}

pub use generated::*;
