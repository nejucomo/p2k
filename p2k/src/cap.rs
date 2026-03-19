//! The capabilities framework for `p2k`
//!
//! # Capabilities
//!
//! The `p2k` system relies on a cryptographic _capabilities model_: the protocol proceeds as participants use their _capabilities_ to perform actions and it prevents any actor from performing such an action without a corresponding capability. These capabilities are cryptographic values which users or programmers may copy or deploy as they see fit, given that they are necessary and sufficient to perform their associated action.
//!
//! ## Capabilities-User Stories
//!
//! ### The Elementary Story
//!
//! Here is the standard flow for `p2k` where each linked rust type corresponds to a `p2k` capability:
//!
//! 1. Alice and Bob have some connection, and Alice wants to enable Bob to send her messages via `p2k`.
//! 2. Alice uses one of her pre-existing [Recipient] capabilities, or creates a new one specifically for this use with Bob, to establish one or more [Route]s.
//! 3. Bob uses the [Sigil] in the [Route] to verify it is self-consistent, and now Bob can rely on that [Sigil] as being one of Alice's henceforth to the degree Bob _already relies on the connection from Alice_ where she sent the [Sigil] (which is included in the [Route]), and to the degree to which Bob can rely on Alice to manage her [Recipient] capability competently.
//! 4. Now that Bob believe's the [Sigil] reliably indicates the [Route] is to Alice, he can post a message via that [Route] to ensure no one can receive that messagee except Alice, or someone, or some system, Alice gives that [Recipient] capability to.
//!
//! **Caveat:** The entire system is predicated on each message being delivered (in a best effort which may fail) to a single entity, but the protocol cannot strictly guarantee this in the case that a single [Recipient] capability is spread among systems or participants. In that case, it may be possible for multiple participants or systems to recover the same message.

mod courier;
mod rauth;
mod recipient;
mod route;
mod sealer;
mod sigil;
mod unsealer;

pub use self::courier::Courier;
pub use self::rauth::RouteAuthorizer;
pub use self::recipient::Recipient;
pub use self::route::Route;
pub use self::sealer::Sealer;
pub use self::sigil::Sigil;
pub use self::unsealer::Unsealer;
