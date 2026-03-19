#![deny(unsafe_code)]

pub mod cli;

/// The (best effort) capability to deliver a sealed message to an associated [Recipient]
pub struct Courier {}

/// The combined capabilities of a [RouteAuthorizer] and [Unsealer]
pub struct Recipient {}

/// The capability to authorize [Route]s, authenticatable by a [Sigil]
pub struct RouteAuthorizer {}

/// The combined capabilities a [Sealer] and [Courier]
pub struct Route {}

/// The capability to encrypt a message to the corresponding [Unsealer]
pub struct Sealer {}

/// The human-legible capability to verify that a corresponding [Recipient] authorizes a [Route]
pub struct Sigil {}

/// The capability to recover a message from the corresponding [Sealer]
pub struct Unsealer {}
