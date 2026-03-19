#![deny(unsafe_code)]

pub mod cli;

/// A [Courier] capability enables delivering a sealed message to a recipient via best effort
pub struct Courier {}

/// A [Recipient] capability consists of a pair of [RouteAuthorizer] and [Unsealer] capabilities
pub struct Recipient {}

/// A [RouteAuthorizer] capability authorizes [Route]s, authenticatable by a [Sigil] capability
pub struct RouteAuthorizer {}

/// A [Route] capability consists of a pair of [Sealer] and [Courier] capabilities
pub struct Route {}

/// A [Sealer] capability encrypts messages such that only the associated [Unsealer] may decrypt them
pub struct Sealer {}

/// A [Sigil] capability verifies that one or more [Route]s were authorized by the corresponding [Recipient]
pub struct Sigil {}

/// An [Unsealer] capability recovers message plaintext from a payload constructed by a corresponding [Sealer]
pub struct Unsealer {}
