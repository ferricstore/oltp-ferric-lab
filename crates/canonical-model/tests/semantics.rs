use oltp_lab_canonical_model::{
    ApplyError, CommitDecision, DatabaseState, NameError, ObjectDraft, ObjectDraftError, ObjectId,
    ObjectType, ReferenceName, Rejection, Transaction, TransactionError, TransactionId,
    apply_commit, begin, delete, observe, plan_commit, put,
};
use proptest::prelude::*;

fn object_id(value: u128) -> ObjectId {
    ObjectId::new(value).expect("test IDs are non-zero")
}

fn transaction_id(value: u128) -> TransactionId {
    TransactionId::new(value).expect("test transaction IDs are non-zero")
}

fn object_type(value: &str) -> ObjectType {
    ObjectType::new(value).expect("test object types are valid")
}

fn reference_name(value: &str) -> ReferenceName {
    ReferenceName::new(value).expect("test reference names are valid")
}

fn draft(payload: impl Into<Vec<u8>>) -> ObjectDraft {
    ObjectDraft::new(object_type("example.object"), payload.into())
}

fn draft_with_reference(payload: impl Into<Vec<u8>>, name: &str, target: ObjectId) -> ObjectDraft {
    draft(payload)
        .with_reference(reference_name(name), target)
        .expect("test reference names are unique")
}

fn commit(state: &DatabaseState, transaction: &Transaction) -> DatabaseState {
    let CommitDecision::Planned(plan) = plan_commit(state, transaction) else {
        panic!("test transaction should produce a commit plan")
    };

    apply_commit(state, plan)
        .expect("fresh plan applies to its base state")
        .into_state()
}

fn seed_two_objects() -> (DatabaseState, ObjectId, ObjectId) {
    let state = DatabaseState::empty();
    let first = object_id(1);
    let second = object_id(2);
    let transaction = begin(&state, transaction_id(1));
    let transaction = put(&state, transaction, first, draft(b"first".to_vec())).unwrap();
    let transaction = put(&state, transaction, second, draft(b"second".to_vec())).unwrap();

    (commit(&state, &transaction), first, second)
}

fn seed_objects(object_count: u8) -> DatabaseState {
    let state = DatabaseState::empty();
    let transaction =
        (0..object_count).fold(begin(&state, transaction_id(1)), |transaction, raw_id| {
            put(
                &state,
                transaction,
                object_id(u128::from(raw_id) + 1),
                draft(vec![raw_id]),
            )
            .unwrap()
        });
    commit(&state, &transaction)
}

#[test]
fn rejects_invalid_identity_and_name_values_at_construction() {
    assert_eq!(ObjectId::new(0), None);
    assert_eq!(TransactionId::new(0), None);
    assert_eq!(ObjectType::new(""), Err(NameError::Empty));
    assert_eq!(
        ReferenceName::new("x".repeat(256)),
        Err(NameError::TooLong {
            maximum_bytes: 255,
            actual_bytes: 256,
        })
    );
}

#[test]
fn rejects_duplicate_reference_and_object_mutation_names() {
    let reference = reference_name("peer");
    let target = object_id(2);
    let duplicate = draft(Vec::new())
        .with_reference(reference.clone(), target)
        .unwrap()
        .with_reference(reference.clone(), target);
    assert_eq!(
        duplicate,
        Err(ObjectDraftError::DuplicateReference(reference))
    );

    let state = DatabaseState::empty();
    let id = object_id(1);
    let transaction = begin(&state, transaction_id(1));
    let transaction = put(&state, transaction, id, draft(Vec::new())).unwrap();
    assert_eq!(
        put(&state, transaction, id, draft(b"again".to_vec())),
        Err(TransactionError::DuplicateMutation(id))
    );
}

#[test]
fn rejects_building_a_transaction_from_a_different_snapshot() {
    let empty = DatabaseState::empty();
    let transaction = begin(&empty, transaction_id(1));
    let creator = begin(&empty, transaction_id(2));
    let creator = put(&empty, creator, object_id(1), draft(Vec::new())).unwrap();
    let changed = commit(&empty, &creator);

    assert_eq!(
        put(&changed, transaction, object_id(2), draft(Vec::new())),
        Err(TransactionError::SnapshotMismatch {
            expected_revision: empty.revision(),
            actual_revision: changed.revision(),
            expected_root: empty.state_root(),
            actual_root: changed.state_root(),
        })
    );
}

#[test]
fn creates_and_reads_a_typed_object() {
    let state = DatabaseState::empty();
    let id = object_id(1);
    let transaction = begin(&state, transaction_id(1));
    let transaction = put(&state, transaction, id, draft(b"payload".to_vec())).unwrap();
    let committed = commit(&state, &transaction);
    let record = committed.object(id).expect("created object is present");

    assert_eq!(committed.revision().get(), 1);
    assert_eq!(record.object_type().as_str(), "example.object");
    assert_eq!(record.payload(), b"payload");
    assert_eq!(record.version().get(), 1);
    assert_ne!(committed.state_root(), state.state_root());
}

#[test]
fn read_only_commit_keeps_state_and_receipt_matches_it() {
    let (state, first, _) = seed_two_objects();
    let transaction = begin(&state, transaction_id(2));
    let (transaction, _) = observe(&state, transaction, first).unwrap();
    let CommitDecision::Planned(plan) = plan_commit(&state, &transaction) else {
        panic!("unchanged read set should plan")
    };
    let committed = apply_commit(&state, plan).unwrap();

    assert_eq!(committed.state(), &state);
    assert_eq!(committed.receipt().transaction_id(), transaction.id());
    assert_eq!(committed.receipt().revision(), state.revision());
    assert_eq!(committed.receipt().state_root(), state.state_root());
}

#[test]
fn atomically_creates_a_two_object_cycle() {
    let state = DatabaseState::empty();
    let first = object_id(1);
    let second = object_id(2);
    let transaction = begin(&state, transaction_id(1));
    let transaction = put(
        &state,
        transaction,
        first,
        draft_with_reference(b"first".to_vec(), "peer", second),
    )
    .unwrap();
    let transaction = put(
        &state,
        transaction,
        second,
        draft_with_reference(b"second".to_vec(), "peer", first),
    )
    .unwrap();
    let committed = commit(&state, &transaction);

    assert_eq!(
        committed.object(first).unwrap().references()[&reference_name("peer")],
        second
    );
    assert_eq!(
        committed.object(second).unwrap().references()[&reference_name("peer")],
        first
    );
}

#[test]
fn rejects_a_dangling_reference_without_changing_state() {
    let state = DatabaseState::empty();
    let source = object_id(1);
    let missing = object_id(2);
    let transaction = begin(&state, transaction_id(1));
    let transaction = put(
        &state,
        transaction,
        source,
        draft_with_reference(Vec::new(), "missing", missing),
    )
    .unwrap();

    let decision = plan_commit(&state, &transaction);

    assert_eq!(
        decision,
        CommitDecision::Rejected(Rejection::DanglingReference {
            source,
            name: reference_name("missing"),
            target: missing,
        })
    );
    assert_eq!(state, DatabaseState::empty());
}

#[test]
fn rejects_deleting_an_object_that_is_still_referenced() {
    let empty = DatabaseState::empty();
    let source = object_id(1);
    let target = object_id(2);
    let transaction = begin(&empty, transaction_id(1));
    let transaction = put(
        &empty,
        transaction,
        source,
        draft_with_reference(Vec::new(), "target", target),
    )
    .unwrap();
    let transaction = put(&empty, transaction, target, draft(Vec::new())).unwrap();
    let state = commit(&empty, &transaction);
    let transaction = begin(&state, transaction_id(2));
    let transaction = delete(&state, transaction, target).unwrap();

    assert_eq!(
        plan_commit(&state, &transaction),
        CommitDecision::Rejected(Rejection::DanglingReference {
            source,
            name: reference_name("target"),
            target,
        })
    );
}

#[test]
fn removes_an_inbound_reference_and_target_atomically() {
    let empty = DatabaseState::empty();
    let source = object_id(1);
    let target = object_id(2);
    let transaction = begin(&empty, transaction_id(1));
    let transaction = put(
        &empty,
        transaction,
        source,
        draft_with_reference(Vec::new(), "target", target),
    )
    .unwrap();
    let transaction = put(&empty, transaction, target, draft(Vec::new())).unwrap();
    let state = commit(&empty, &transaction);
    let transaction = begin(&state, transaction_id(2));
    let transaction = put(&state, transaction, source, draft(Vec::new())).unwrap();
    let transaction = delete(&state, transaction, target).unwrap();
    let committed = commit(&state, &transaction);

    assert!(committed.object(source).unwrap().references().is_empty());
    assert!(committed.object(target).is_none());
}

#[test]
fn permits_non_overlapping_writes_from_the_same_snapshot() {
    let (snapshot, first, second) = seed_two_objects();
    let first_transaction = begin(&snapshot, transaction_id(2));
    let first_transaction = put(
        &snapshot,
        first_transaction,
        first,
        draft(b"first-updated".to_vec()),
    )
    .unwrap();
    let second_transaction = begin(&snapshot, transaction_id(3));
    let second_transaction = put(
        &snapshot,
        second_transaction,
        second,
        draft(b"second-updated".to_vec()),
    )
    .unwrap();

    let after_first = commit(&snapshot, &first_transaction);
    let after_both = commit(&after_first, &second_transaction);

    assert_eq!(
        after_both.object(first).unwrap().payload(),
        b"first-updated"
    );
    assert_eq!(
        after_both.object(second).unwrap().payload(),
        b"second-updated"
    );
    assert_eq!(after_both.revision().get(), snapshot.revision().get() + 2);
}

#[test]
fn conflicts_concurrent_updates_to_the_same_object() {
    let (snapshot, first, _) = seed_two_objects();
    let left = begin(&snapshot, transaction_id(2));
    let left = put(&snapshot, left, first, draft(b"left".to_vec())).unwrap();
    let right = begin(&snapshot, transaction_id(3));
    let right = put(&snapshot, right, first, draft(b"right".to_vec())).unwrap();
    let after_left = commit(&snapshot, &left);

    let CommitDecision::Conflict(conflict) = plan_commit(&after_left, &right) else {
        panic!("the second write must conflict")
    };

    assert_eq!(conflict.object_ids(), &[first]);
    assert_eq!(after_left.object(first).unwrap().payload(), b"left");
}

#[test]
fn conflicts_when_a_point_read_becomes_stale() {
    let (snapshot, first, second) = seed_two_objects();
    let reader = begin(&snapshot, transaction_id(2));
    let (reader, observed) = observe(&snapshot, reader, first).unwrap();
    assert_eq!(observed.unwrap().payload(), b"first");
    let reader = put(
        &snapshot,
        reader,
        second,
        draft(b"depends-on-first".to_vec()),
    )
    .unwrap();
    let writer = begin(&snapshot, transaction_id(3));
    let writer = put(&snapshot, writer, first, draft(b"changed".to_vec())).unwrap();
    let changed = commit(&snapshot, &writer);

    let CommitDecision::Conflict(conflict) = plan_commit(&changed, &reader) else {
        panic!("the stale read must conflict")
    };

    assert_eq!(conflict.object_ids(), &[first]);
    assert_eq!(changed.object(second).unwrap().payload(), b"second");
}

#[test]
fn state_root_is_independent_of_mutation_and_reference_insertion_order() {
    let empty = DatabaseState::empty();
    let first = object_id(1);
    let second = object_id(2);
    let third = object_id(3);

    let first_draft = draft(Vec::new())
        .with_reference(reference_name("z"), third)
        .unwrap()
        .with_reference(reference_name("a"), second)
        .unwrap();
    let second_draft = draft(Vec::new())
        .with_reference(reference_name("a"), second)
        .unwrap()
        .with_reference(reference_name("z"), third)
        .unwrap();

    let left = begin(&empty, transaction_id(1));
    let left = put(&empty, left, first, first_draft).unwrap();
    let left = put(&empty, left, second, draft(Vec::new())).unwrap();
    let left = put(&empty, left, third, draft(Vec::new())).unwrap();

    let right = begin(&empty, transaction_id(2));
    let right = put(&empty, right, third, draft(Vec::new())).unwrap();
    let right = put(&empty, right, second, draft(Vec::new())).unwrap();
    let right = put(&empty, right, first, second_draft).unwrap();

    let left_state = commit(&empty, &left);
    let right_state = commit(&empty, &right);

    assert_eq!(left_state, right_state);
    assert_eq!(left_state.state_root(), right_state.state_root());
}

#[test]
fn rejects_applying_a_plan_to_a_changed_base_state() {
    let (snapshot, first, second) = seed_two_objects();
    let stale = begin(&snapshot, transaction_id(2));
    let stale = put(&snapshot, stale, first, draft(b"first-new".to_vec())).unwrap();
    let CommitDecision::Planned(stale_plan) = plan_commit(&snapshot, &stale) else {
        panic!("transaction should plan against its snapshot")
    };

    let other = begin(&snapshot, transaction_id(3));
    let other = put(&snapshot, other, second, draft(b"second-new".to_vec())).unwrap();
    let changed = commit(&snapshot, &other);

    assert_eq!(
        apply_commit(&changed, stale_plan),
        Err(ApplyError::StalePlan {
            planned_revision: snapshot.revision(),
            actual_revision: changed.revision(),
        })
    );
}

fn replay_payload_history(history: &[(u8, Vec<u8>)]) -> DatabaseState {
    history.iter().enumerate().fold(
        DatabaseState::empty(),
        |state, (index, (raw_id, payload))| {
            let id = object_id(u128::from(*raw_id) + 1);
            let transaction = begin(&state, transaction_id(u128::try_from(index).unwrap() + 1));
            let transaction = put(&state, transaction, id, draft(payload.clone())).unwrap();
            commit(&state, &transaction)
        },
    )
}

proptest! {
    #[test]
    fn identical_histories_produce_identical_state_roots(
        history in prop::collection::vec((0_u8..32, prop::collection::vec(any::<u8>(), 0..64)), 0..64),
    ) {
        let first = replay_payload_history(&history);
        let second = replay_payload_history(&history);

        prop_assert_eq!(first.state_root(), second.state_root());
        prop_assert_eq!(first, second);
    }

    #[test]
    fn generated_committed_graphs_have_no_dangling_references(
        size in 1_u8..24,
        edges in prop::collection::vec((0_u8..24, 0_u8..24), 0..96),
    ) {
        let state = DatabaseState::empty();
        let mut drafts = (0..size)
            .map(|raw_id| (object_id(u128::from(raw_id) + 1), draft(Vec::new())))
            .collect::<std::collections::BTreeMap<_, _>>();

        for (edge_index, (raw_source, raw_target)) in edges.into_iter().enumerate() {
            let source = object_id(u128::from(raw_source % size) + 1);
            let target = object_id(u128::from(raw_target % size) + 1);
            let name = reference_name(&format!("edge-{edge_index}"));
            let next = drafts.remove(&source).unwrap().with_reference(name, target).unwrap();
            drafts.insert(source, next);
        }

        let transaction = drafts.into_iter().fold(
            begin(&state, transaction_id(1)),
            |transaction, (id, object)| put(&state, transaction, id, object).unwrap(),
        );
        let committed = commit(&state, &transaction);

        for record in committed.objects().values() {
            for target in record.references().values() {
                prop_assert!(committed.object(*target).is_some());
            }
        }
    }

    #[test]
    fn generated_conflict_sets_are_sorted_and_unique(size in 1_u8..24) {
        let snapshot = seed_objects(size);
        let mut stale = begin(&snapshot, transaction_id(2));
        for raw_id in (0..size).rev() {
            (stale, _) = observe(
                &snapshot,
                stale,
                object_id(u128::from(raw_id) + 1),
            )
            .unwrap();
        }

        let writer = (0..size).fold(
            begin(&snapshot, transaction_id(3)),
            |transaction, raw_id| {
                put(
                    &snapshot,
                    transaction,
                    object_id(u128::from(raw_id) + 1),
                    draft(vec![raw_id, 42]),
                )
                .unwrap()
            },
        );
        let changed = commit(&snapshot, &writer);
        let CommitDecision::Conflict(conflict) = plan_commit(&changed, &stale) else {
            return Err(TestCaseError::fail("every observed object should conflict"));
        };
        let expected = (0..size)
            .map(|raw_id| object_id(u128::from(raw_id) + 1))
            .collect::<Vec<_>>();

        prop_assert_eq!(conflict.object_ids(), expected.as_slice());
    }

    #[test]
    fn writing_revisions_and_object_versions_increase_monotonically(
        history in prop::collection::vec((0_u8..8, any::<u8>()), 1..48),
    ) {
        let mut state = DatabaseState::empty();
        for (index, (raw_id, payload)) in history.into_iter().enumerate() {
            let id = object_id(u128::from(raw_id) + 1);
            let previous_revision = state.revision().get();
            let previous_version = state.object(id).map(|record| record.version().get());
            let transaction = begin(
                &state,
                transaction_id(u128::try_from(index).unwrap() + 1),
            );
            let transaction = put(&state, transaction, id, draft(vec![payload])).unwrap();
            state = commit(&state, &transaction);

            prop_assert_eq!(state.revision().get(), previous_revision + 1);
            prop_assert_eq!(
                state.object(id).unwrap().version().get(),
                previous_version.map_or(1, |version| version + 1),
            );
        }
    }

    #[test]
    fn generated_rejections_preserve_input_state_and_root(
        source in 1_u16..1024,
        target in 1024_u16..2048,
        payload in prop::collection::vec(any::<u8>(), 0..64),
    ) {
        let state = DatabaseState::empty();
        let source = object_id(u128::from(source));
        let target = object_id(u128::from(target));
        let before = state.clone();
        let transaction = begin(&state, transaction_id(1));
        let transaction = put(
            &state,
            transaction,
            source,
            draft_with_reference(payload, "missing", target),
        )
        .unwrap();

        let rejected = matches!(
            plan_commit(&state, &transaction),
            CommitDecision::Rejected(Rejection::DanglingReference { .. })
        );
        prop_assert!(rejected);
        prop_assert_eq!(state.state_root(), before.state_root());
        prop_assert_eq!(state, before);
    }
}
