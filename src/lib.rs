//! weeger is the feedback layer of the tectic suite.
//!
//! - takeln runs the agent: durable steps, approval gates, budgets.
//! - Reede governs it and proves what it did: leash, signed receipts.
//! - weeger learns from the people who correct it: signals, judgements, lessons.
//!
//! The code lives in the `reede` crate, so that a signal and the receipt of the
//! run it judges share one identity. This crate re-exports the feedback modules
//! under their own name and adds no behaviour. Types are the same types: a
//! `weeger::signal::Signal` is a `reede::signal::Signal`.
//!
//! Start with `examples/feedback.rs`, then `examples/suite.rs` for all three parts.

#![forbid(unsafe_code)]

/// Lessons: propose, approve, apply, roll back.
pub use reede::consumer;
/// Section-level diffs of what a person changed, as signals.
pub use reede::correction;
/// The error type every fallible call here returns.
pub use reede::error;
/// Golden cases and the replay harness.
pub use reede::golden;
/// Signal producers and their watermarks.
pub use reede::producer;
/// Explicit ratings.
pub use reede::rating;
/// Signals to judgements.
pub use reede::reducer;
/// Append-only feedback evidence.
pub use reede::signal;
/// The artifact that feedback is about.
pub use reede::subject;
