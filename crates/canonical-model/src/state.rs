use std::collections::BTreeMap;

use crate::{ObjectId, ObjectRecord, StateRoot, state_root};

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
/// Monotonic revision of a committed database state.
pub struct StateRevision(u64);

impl StateRevision {
    /// Returns the numeric revision.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }

    pub(crate) const fn checked_next(self) -> Option<Self> {
        match self.0.checked_add(1) {
            Some(value) => Some(Self(value)),
            None => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
/// Immutable canonical object database state.
pub struct DatabaseState {
    pub(crate) revision: StateRevision,
    pub(crate) objects: BTreeMap<ObjectId, ObjectRecord>,
    state_root: StateRoot,
}

impl Default for DatabaseState {
    fn default() -> Self {
        Self::from_parts(StateRevision::default(), BTreeMap::new())
    }
}

impl DatabaseState {
    /// Constructs revision zero with no objects.
    #[must_use]
    pub fn empty() -> Self {
        Self::default()
    }

    pub(crate) fn from_parts(
        revision: StateRevision,
        objects: BTreeMap<ObjectId, ObjectRecord>,
    ) -> Self {
        let state_root = state_root::calculate(revision, &objects);
        Self {
            revision,
            objects,
            state_root,
        }
    }

    /// Returns the state revision.
    #[must_use]
    pub const fn revision(&self) -> StateRevision {
        self.revision
    }

    /// Looks up an object by stable identity.
    #[must_use]
    pub fn object(&self, id: ObjectId) -> Option<&ObjectRecord> {
        self.objects.get(&id)
    }

    /// Returns every object in canonical identity order.
    #[must_use]
    pub fn objects(&self) -> &BTreeMap<ObjectId, ObjectRecord> {
        &self.objects
    }

    /// Returns the eagerly derived root of revision, versions, and object data.
    #[must_use]
    pub fn state_root(&self) -> StateRoot {
        self.state_root
    }
}
