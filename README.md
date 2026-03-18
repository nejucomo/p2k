# `p2k` - Post to Key

## Use Cases

`p2k` aims to support a variety of applications specifically in the niche of:

- pseudonymous usage
- strong privacy, censorship resistance, and decentralization
- high latency, long form comms
- agoric markets (pay for content, subscribe to posts, pay for storage, pay for services, tutoring, AI agent herding, customer relationship management, invoicing, etc...) 
  - This aspect

Some anticipated "early" applications:

- point-to-point long form mail.
- one-to-many blog or subscription style publications.

Possible / medium term applications:

- high latency, high privacy, intermittent connectivity cryptocurrency transaction delivery
- file distribution, archive distribution
- pseudonymous group discussions

Some ambitious ideal applications:

- "the email killer" (the dream never dies!)
- An SSO Killer: bootstrap to web/mobile SSO from pseudonymous p2k ecosystem.

## Features

The Post-to-Key protocol aims to support these features:

- A concise `post-cap` capability enables "posting" messages to a corresponding `unsealer-cap`.
- The `*cap` values are capabilities with these properties:
  - The values are opaque strings for each manipulation by humans and code.
  - Any copy of a value enables a best effort attempt to invoke the associated capability. For example, a `post-cap` enables a best effort attempt to post a message to an associated `unsealer`.
  - It should be impossible to invoke the associated capability without knowledge of (a literal copy) of the `*cap` value.
- Message distribution is:
  - best effort: there are no certain guarantees on delivery, delivery latency, or the `unsealer-cap` currente existence. It is "fire and forget".
  - potentially high latency for the benefits of: routing agility, routing privacy, and large message size.
  - no guaranteed ordering: any subset of messages posted may arrive in any order to an `unsealer-cap`
  - lacks sender-identity: Since a `post-cap` is just data which might be copied by various users or use cases, there's no guarantee a priori of who or how many senders may post messages to an unsealer or any distinction between them. Specific use cases have two options if they need unsealers to authenticate sender relationships:
    - expect/ask a sender not to distribute a `post-cap`, so that the unsealer can assume that specific sender.
    - require the message contents to authenticate some sender relationship, history, or identity.
- Programmatic use:
  - While the pure base message posting and distribution layer can be used for any kind of message by users and applications, the `p2k` distribution network(s) rely on a meta-API convention for enabling different unsealers to provide different APIs.
- Agorism
  - The ecosystem provides opt-in ways for users to pay for infrastructure. This is not required for successful uses of `p2k`, but it enables a sustainable and growing ecosystem for infrastructure provision or end-user services/products. (Example: "a store-and-forward subscription service")
- Infrastructure
  - `post-cap` is as "delivery agnostic" as can be at the base layer:
    - `unsealer-cap` has no message distribution dependencies what-so-ever.
    - By contrast, a `post-cap` must include both cryptographic info for ensuring only the unsealer can recover posted messages and (authentically bound) _delivery instructions_.
    - Different distribution mechanisms have associated delivery instructions. For example, a simplistic `http`-based distribution mechanism could use a url as delivery instructions.
