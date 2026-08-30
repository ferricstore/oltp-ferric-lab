use std::collections::BTreeMap;

use blake3::Hasher;

use crate::{ObjectId, ObjectRecord, StateRevision};

const ROOT_DOMAIN: &[u8] = b"ferricstore.oltp-lab.canonical-state.v1\0";
const OBJECT_DOMAIN: &[u8] = b"ferricstore.oltp-lab.object.v1\0";
const TYPE_DOMAIN: &[u8] = b"ferricstore.oltp-lab.object-type.v1\0";
const PAYLOAD_DOMAIN: &[u8] = b"ferricstore.oltp-lab.payload.v1\0";
const REFERENCES_DOMAIN: &[u8] = b"ferricstore.oltp-lab.references.v1\0";
const REFERENCE_DOMAIN: &[u8] = b"ferricstore.oltp-lab.reference.v1\0";
const REFERENCE_NAME_DOMAIN: &[u8] = b"ferricstore.oltp-lab.reference-name.v1\0";

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
/// Deterministic BLAKE3 checksum of one canonical database state.
pub struct StateRoot([u8; 32]);

impl StateRoot {
    /// Returns the 32-byte root value.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

fn hash_value(domain: &[u8], value: &[u8]) -> blake3::Hash {
    let mut hasher = Hasher::new();
    hasher.update(domain);
    hasher.update(value);
    hasher.finalize()
}

fn hash_record(record: &ObjectRecord) -> blake3::Hash {
    let mut reference_hasher = Hasher::new();
    reference_hasher.update(REFERENCES_DOMAIN);
    for (name, target) in record.references() {
        let mut entry_hasher = Hasher::new();
        entry_hasher.update(REFERENCE_DOMAIN);
        entry_hasher.update(hash_value(REFERENCE_NAME_DOMAIN, name.as_str().as_bytes()).as_bytes());
        entry_hasher.update(&target.get().to_be_bytes());
        reference_hasher.update(entry_hasher.finalize().as_bytes());
    }

    let mut hasher = Hasher::new();
    hasher.update(OBJECT_DOMAIN);
    hasher.update(&record.version().get().to_be_bytes());
    hasher.update(hash_value(TYPE_DOMAIN, record.object_type().as_str().as_bytes()).as_bytes());
    hasher.update(hash_value(PAYLOAD_DOMAIN, record.payload()).as_bytes());
    hasher.update(reference_hasher.finalize().as_bytes());
    hasher.finalize()
}

pub(crate) fn calculate(
    revision: StateRevision,
    objects: &BTreeMap<ObjectId, ObjectRecord>,
) -> StateRoot {
    let mut hasher = Hasher::new();
    hasher.update(ROOT_DOMAIN);
    hasher.update(&revision.get().to_be_bytes());

    for (id, record) in objects {
        hasher.update(&id.get().to_be_bytes());
        hasher.update(hash_record(record).as_bytes());
    }

    StateRoot(*hasher.finalize().as_bytes())
}
