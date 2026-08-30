//! Pure, deterministic reference semantics for object-graph point transactions.
//!
//! This crate is a conformance oracle. It separates transaction construction,
//! commit planning, and plan application without performing I/O, reading
//! clocks, using randomness, or depending on an async runtime.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod commit;
mod identity;
mod object;
mod state;
mod state_root;
mod transaction;

pub use commit::{
    ApplyError, CommitDecision, CommitPlan, CommitReceipt, CommittedState, Conflict, Rejection,
    apply_commit, plan_commit,
};
pub use identity::{ObjectId, TransactionId};
pub use object::{
    NameError, ObjectDraft, ObjectDraftError, ObjectRecord, ObjectType, ObjectVersion,
    ReferenceName,
};
pub use state::{DatabaseState, StateRevision};
pub use state_root::StateRoot;
pub use transaction::{Transaction, TransactionError, begin, delete, observe, put};
