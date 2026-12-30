#![cfg_attr(false, no_std)]
#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used)]
#![warn(clippy::pedantic)]
//#![warn(missing_docs)]
#![warn(unused_imports)]

#[cfg(feature = "client")]
pub mod client;

#[cfg(feature = "desktop")]
pub mod desktop;

#[cfg(feature = "server")]
pub mod server;
