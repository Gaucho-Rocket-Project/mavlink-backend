//! Custom MAVLink message definitions for ground support equipment.
//!
//! Message definitions are generated from MAVLink XML files
//! at compile time.

#[doc(hidden)]
pub mod dialects;

#[doc(hidden)]
pub use dialects::gse;

#[doc(hidden)]
pub use dialects::gse::*;

// Document custom message types only.
#[doc(inline)]
pub use dialects::gse::{
    DAQ_CONTROL_ACK_DATA, DAQ_CONTROL_DATA, DAQ_LOAD_CELL_DATA, DAQ_SENSORS_DATA,
    GSE_RELAY_CONTROL_DATA, GSE_RELAY_STATUS_DATA, GSE_STATUS_DATA,
};
