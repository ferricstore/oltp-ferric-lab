use std::collections::{BTreeMap, btree_map::Entry};

use crate::{
    DatabaseState, ObjectDraft, ObjectId, ObjectRecord, ObjectVersion, StateRevision, StateRoot,
    TransactionId,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ObservedVersion {
    Missing,
    Present(ObjectVersion),
}

impl ObservedVersion {
    pub(crate) fn from_record(record: Option<&ObjectRecord>) -> Self {
        match record {
            Some(record) => Self::Present(record.version()),
            None => Self::Missing,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Mutation {
    Put(ObjectDraft),
    Delete,
}

#[derive(Clone, Debug, Eq, PartialEq)]
/// Immutable transaction under construction against one exact snapshot.
pub struct Transaction {
    id: TransactionId,
    snapshot_revision: StateRevision,
    snapshot_root: StateRoot,
    observations: BTreeMap<ObjectId, ObservedVersion>,
    mutations: BTreeMap<ObjectId, Mutation>,
}

impl Transaction {
    /// Returns the transaction identity.
    #[must_use]
    pub const fn id(&self) -> TransactionId {
        self.id
    }

    /// Returns the revision of the bound snapshot.
    #[must_use]
    pub const fn snapshot_revision(&self) -> StateRevision {
        self.snapshot_revision
    }

    pub(crate) fn observations(&self) -> &BTreeMap<ObjectId, ObservedVersion> {
        &self.observations
    }

    pub(crate) fn mutations(&self) -> &BTreeMap<ObjectId, Mutation> {
        &self.mutations
    }

    fn ensure_snapshot(&self, snapshot: &DatabaseState) -> Result<(), TransactionError> {
        let actual_root = snapshot.state_root();
        if self.snapshot_revision == snapshot.revision() && self.snapshot_root == actual_root {
            Ok(())
        } else {
            Err(TransactionError::SnapshotMismatch {
                expected_revision: self.snapshot_revision,
                actual_revision: snapshot.revision(),
                expected_root: self.snapshot_root,
                actual_root,
            })
        }
    }

    fn observe(&mut self, id: ObjectId, record: Option<&ObjectRecord>) {
        self.observations
            .entry(id)
            .or_insert_with(|| ObservedVersion::from_record(record));
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// Reason transaction construction cannot continue.
pub enum TransactionError {
    /// The supplied state is not the transaction's exact bound snapshot.
    SnapshotMismatch {
        /// Revision recorded when the transaction began.
        expected_revision: StateRevision,
        /// Revision of the supplied state.
        actual_revision: StateRevision,
        /// Root recorded when the transaction began.
        expected_root: StateRoot,
        /// Root of the supplied state.
        actual_root: StateRoot,
    },
    /// A delete requires an object that is absent from the snapshot.
    MissingObject(ObjectId),
    /// Each transaction carries at most one final mutation per object.
    DuplicateMutation(ObjectId),
}

/// Begins an empty transaction bound to the exact supplied snapshot.
#[must_use]
pub fn begin(snapshot: &DatabaseState, id: TransactionId) -> Transaction {
    Transaction {
        id,
        snapshot_revision: snapshot.revision(),
        snapshot_root: snapshot.state_root(),
        observations: BTreeMap::new(),
        mutations: BTreeMap::new(),
    }
}

/// Observes an optional point value and returns the updated transaction.
pub fn observe(
    snapshot: &DatabaseState,
    mut transaction: Transaction,
    id: ObjectId,
) -> Result<(Transaction, Option<ObjectRecord>), TransactionError> {
    transaction.ensure_snapshot(snapshot)?;
    let record = snapshot.object(id).cloned();
    transaction.observe(id, record.as_ref());
    Ok((transaction, record))
}

/// Stages one final create or replacement value and returns the updated transaction.
pub fn put(
    snapshot: &DatabaseState,
    mut transaction: Transaction,
    id: ObjectId,
    draft: ObjectDraft,
) -> Result<Transaction, TransactionError> {
    transaction.ensure_snapshot(snapshot)?;
    match transaction.mutations.entry(id) {
        Entry::Occupied(_) => return Err(TransactionError::DuplicateMutation(id)),
        Entry::Vacant(entry) => {
            entry.insert(Mutation::Put(draft));
        }
    }
    transaction.observe(id, snapshot.object(id));
    Ok(transaction)
}

/// Stages deletion of an existing snapshot object.
pub fn delete(
    snapshot: &DatabaseState,
    mut transaction: Transaction,
    id: ObjectId,
) -> Result<Transaction, TransactionError> {
    transaction.ensure_snapshot(snapshot)?;
    let record = snapshot
        .object(id)
        .ok_or(TransactionError::MissingObject(id))?;
    match transaction.mutations.entry(id) {
        Entry::Occupied(_) => return Err(TransactionError::DuplicateMutation(id)),
        Entry::Vacant(entry) => {
            entry.insert(Mutation::Delete);
        }
    }
    transaction.observe(id, Some(record));
    Ok(transaction)
}
