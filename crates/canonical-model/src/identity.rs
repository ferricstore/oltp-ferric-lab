use std::num::NonZeroU128;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
/// Stable, non-zero identity of one logical object.
pub struct ObjectId(NonZeroU128);

impl ObjectId {
    /// Constructs an identity, returning `None` for the reserved zero value.
    #[must_use]
    pub const fn new(value: u128) -> Option<Self> {
        match NonZeroU128::new(value) {
            Some(value) => Some(Self(value)),
            None => None,
        }
    }

    /// Returns the integer representation.
    #[must_use]
    pub const fn get(self) -> u128 {
        self.0.get()
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
/// Stable, non-zero identity of one logical transaction attempt.
pub struct TransactionId(NonZeroU128);

impl TransactionId {
    /// Constructs an identity, returning `None` for the reserved zero value.
    #[must_use]
    pub const fn new(value: u128) -> Option<Self> {
        match NonZeroU128::new(value) {
            Some(value) => Some(Self(value)),
            None => None,
        }
    }

    /// Returns the integer representation.
    #[must_use]
    pub const fn get(self) -> u128 {
        self.0.get()
    }
}
