use crate::{
    DatabaseState, ObjectId, ObjectRecord, ObjectVersion, ReferenceName, StateRevision, StateRoot,
    Transaction, TransactionId,
    transaction::{Mutation, ObservedVersion},
};

#[derive(Clone, Debug, Eq, PartialEq)]
/// Semantic reason a transaction cannot produce a commit plan.
pub enum Rejection {
    /// The projected committed graph contains an unresolved reference.
    DanglingReference {
        /// Object containing the unresolved reference.
        source: ObjectId,
        /// Name of the unresolved reference.
        name: ReferenceName,
        /// Missing target identity.
        target: ObjectId,
    },
    /// Updating this object would exceed the canonical version space.
    ObjectVersionOverflow {
        /// Object whose next version cannot be represented.
        object_id: ObjectId,
    },
    /// A writing transaction would exceed the canonical state revision space.
    StateRevisionOverflow,
}

#[derive(Clone, Debug, Eq, PartialEq)]
/// Canonically ordered objects whose observations became stale.
pub struct Conflict {
    object_ids: Vec<ObjectId>,
}

impl Conflict {
    /// Returns conflicting identities in ascending canonical order.
    #[must_use]
    pub fn object_ids(&self) -> &[ObjectId] {
        &self.object_ids
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
/// Validated, immutable transition from one exact base state.
pub struct CommitPlan {
    base_revision: StateRevision,
    base_root: StateRoot,
    transaction_id: TransactionId,
    next_state: DatabaseState,
}

#[derive(Clone, Debug, Eq, PartialEq)]
/// Pure terminal decision produced by commit planning.
pub enum CommitDecision {
    /// All observations and graph invariants pass.
    Planned(CommitPlan),
    /// At least one point observation is stale.
    Conflict(Conflict),
    /// The projected transition violates canonical semantics.
    Rejected(Rejection),
}

fn current_observation(state: &DatabaseState, id: ObjectId) -> ObservedVersion {
    ObservedVersion::from_record(state.object(id))
}

fn find_dangling_reference(state: &DatabaseState) -> Option<Rejection> {
    state.objects().iter().find_map(|(source, record)| {
        record.references().iter().find_map(|(name, target)| {
            (!state.objects().contains_key(target)).then(|| Rejection::DanglingReference {
                source: *source,
                name: name.clone(),
                target: *target,
            })
        })
    })
}

/// Validates observations and the projected graph without changing input state.
#[must_use]
pub fn plan_commit(state: &DatabaseState, transaction: &Transaction) -> CommitDecision {
    let conflicting_objects = transaction
        .observations()
        .iter()
        .filter_map(|(id, expected)| (current_observation(state, *id) != *expected).then_some(*id))
        .collect::<Vec<_>>();

    if !conflicting_objects.is_empty() {
        return CommitDecision::Conflict(Conflict {
            object_ids: conflicting_objects,
        });
    }

    let next_revision = if transaction.mutations().is_empty() {
        state.revision()
    } else {
        let Some(revision) = state.revision().checked_next() else {
            return CommitDecision::Rejected(Rejection::StateRevisionOverflow);
        };
        revision
    };

    let mut objects = state.objects().clone();
    for (id, mutation) in transaction.mutations() {
        match mutation {
            Mutation::Put(draft) => {
                let version = match state.object(*id) {
                    Some(record) => {
                        let Some(version) = record.version().checked_next() else {
                            return CommitDecision::Rejected(Rejection::ObjectVersionOverflow {
                                object_id: *id,
                            });
                        };
                        version
                    }
                    None => ObjectVersion::FIRST,
                };
                objects.insert(*id, ObjectRecord::from_draft(draft.clone(), version));
            }
            Mutation::Delete => {
                objects.remove(id);
            }
        }
    }

    let next_state = DatabaseState::from_parts(next_revision, objects);
    if let Some(rejection) = find_dangling_reference(&next_state) {
        return CommitDecision::Rejected(rejection);
    }

    CommitDecision::Planned(CommitPlan {
        base_revision: state.revision(),
        base_root: state.state_root(),
        transaction_id: transaction.id(),
        next_state,
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// Reason a previously valid plan cannot be applied.
pub enum ApplyError {
    /// The supplied base state is not the exact state used during planning.
    StalePlan {
        /// Revision used to produce the plan.
        planned_revision: StateRevision,
        /// Revision of the supplied state.
        actual_revision: StateRevision,
    },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// Client-visible proof of one applied canonical transition.
pub struct CommitReceipt {
    transaction_id: TransactionId,
    revision: StateRevision,
    state_root: StateRoot,
}

impl CommitReceipt {
    /// Returns the transaction identity.
    #[must_use]
    pub const fn transaction_id(self) -> TransactionId {
        self.transaction_id
    }

    /// Returns the committed state revision.
    #[must_use]
    pub const fn revision(self) -> StateRevision {
        self.revision
    }

    /// Returns the committed canonical state root.
    #[must_use]
    pub const fn state_root(self) -> StateRoot {
        self.state_root
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
/// New immutable state and receipt returned by plan application.
pub struct CommittedState {
    state: DatabaseState,
    receipt: CommitReceipt,
}

impl CommittedState {
    /// Borrows the committed state.
    #[must_use]
    pub fn state(&self) -> &DatabaseState {
        &self.state
    }

    /// Returns the commit receipt.
    #[must_use]
    pub const fn receipt(&self) -> CommitReceipt {
        self.receipt
    }

    /// Consumes the result and returns the committed state.
    #[must_use]
    pub fn into_state(self) -> DatabaseState {
        self.state
    }
}

/// Applies a plan only when the supplied state is its exact planned base.
pub fn apply_commit(state: &DatabaseState, plan: CommitPlan) -> Result<CommittedState, ApplyError> {
    if plan.base_revision != state.revision() || plan.base_root != state.state_root() {
        return Err(ApplyError::StalePlan {
            planned_revision: plan.base_revision,
            actual_revision: state.revision(),
        });
    }

    let receipt = CommitReceipt {
        transaction_id: plan.transaction_id,
        revision: plan.next_state.revision(),
        state_root: plan.next_state.state_root(),
    };
    Ok(CommittedState {
        state: plan.next_state,
        receipt,
    })
}
