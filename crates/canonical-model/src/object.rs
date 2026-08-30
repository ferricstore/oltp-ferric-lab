use std::collections::BTreeMap;

use crate::ObjectId;

const MAX_NAME_BYTES: usize = 255;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// Reason a type tag or reference name is invalid.
pub enum NameError {
    /// The value contains no bytes.
    Empty,
    /// The UTF-8 representation exceeds the canonical size limit.
    TooLong {
        /// Maximum accepted UTF-8 byte length.
        maximum_bytes: usize,
        /// Observed UTF-8 byte length.
        actual_bytes: usize,
    },
}

fn validate_name(value: String) -> Result<Box<str>, NameError> {
    let byte_length = value.len();
    if value.is_empty() {
        Err(NameError::Empty)
    } else if byte_length > MAX_NAME_BYTES {
        Err(NameError::TooLong {
            maximum_bytes: MAX_NAME_BYTES,
            actual_bytes: byte_length,
        })
    } else {
        Ok(value.into_boxed_str())
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
/// Validated application-defined object type tag.
pub struct ObjectType(Box<str>);

impl ObjectType {
    /// Validates and constructs a non-empty type tag of at most 255 UTF-8 bytes.
    pub fn new(value: impl Into<String>) -> Result<Self, NameError> {
        validate_name(value.into()).map(Self)
    }

    /// Returns the type tag.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
/// Validated name of one outgoing object reference.
pub struct ReferenceName(Box<str>);

impl ReferenceName {
    /// Validates and constructs a non-empty name of at most 255 UTF-8 bytes.
    pub fn new(value: impl Into<String>) -> Result<Self, NameError> {
        validate_name(value.into()).map(Self)
    }

    /// Returns the reference name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
/// Reason an object draft cannot be constructed.
pub enum ObjectDraftError {
    /// A reference with this name already exists in the draft.
    DuplicateReference(ReferenceName),
}

#[derive(Clone, Debug, Eq, PartialEq)]
/// Unversioned replacement value staged by a transaction.
pub struct ObjectDraft {
    pub(crate) object_type: ObjectType,
    pub(crate) payload: Vec<u8>,
    pub(crate) references: BTreeMap<ReferenceName, ObjectId>,
}

impl ObjectDraft {
    /// Constructs a draft with no outgoing references.
    #[must_use]
    pub fn new(object_type: ObjectType, payload: Vec<u8>) -> Self {
        Self {
            object_type,
            payload,
            references: BTreeMap::new(),
        }
    }

    /// Returns a new draft with one reference, rejecting duplicate names.
    pub fn with_reference(
        mut self,
        name: ReferenceName,
        target: ObjectId,
    ) -> Result<Self, ObjectDraftError> {
        if self.references.contains_key(&name) {
            return Err(ObjectDraftError::DuplicateReference(name));
        }

        self.references.insert(name, target);
        Ok(self)
    }

    /// Returns the application-defined type tag.
    #[must_use]
    pub fn object_type(&self) -> &ObjectType {
        &self.object_type
    }

    /// Returns the opaque application payload.
    #[must_use]
    pub fn payload(&self) -> &[u8] {
        &self.payload
    }

    /// Returns outgoing references in canonical name order.
    #[must_use]
    pub fn references(&self) -> &BTreeMap<ReferenceName, ObjectId> {
        &self.references
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
/// Monotonic version of one committed object identity.
pub struct ObjectVersion(u64);

impl ObjectVersion {
    pub(crate) const FIRST: Self = Self(1);

    /// Returns the numeric version.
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
/// One committed, versioned object value.
pub struct ObjectRecord {
    pub(crate) object_type: ObjectType,
    pub(crate) payload: Vec<u8>,
    pub(crate) references: BTreeMap<ReferenceName, ObjectId>,
    pub(crate) version: ObjectVersion,
}

impl ObjectRecord {
    pub(crate) fn from_draft(draft: ObjectDraft, version: ObjectVersion) -> Self {
        Self {
            object_type: draft.object_type,
            payload: draft.payload,
            references: draft.references,
            version,
        }
    }

    /// Returns the application-defined type tag.
    #[must_use]
    pub fn object_type(&self) -> &ObjectType {
        &self.object_type
    }

    /// Returns the opaque application payload.
    #[must_use]
    pub fn payload(&self) -> &[u8] {
        &self.payload
    }

    /// Returns outgoing references in canonical name order.
    #[must_use]
    pub fn references(&self) -> &BTreeMap<ReferenceName, ObjectId> {
        &self.references
    }

    /// Returns the committed object version.
    #[must_use]
    pub const fn version(&self) -> ObjectVersion {
        self.version
    }
}
