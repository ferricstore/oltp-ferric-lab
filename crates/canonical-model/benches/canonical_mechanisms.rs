use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use oltp_lab_canonical_model::{
    CommitDecision, DatabaseState, ObjectDraft, ObjectId, ObjectType, TransactionId, apply_commit,
    begin, plan_commit, put,
};

fn object_id(value: usize) -> ObjectId {
    let value = u128::try_from(value).expect("benchmark sizes fit u128") + 1;
    ObjectId::new(value).expect("benchmark object IDs are non-zero")
}

fn transaction_id(value: u128) -> TransactionId {
    TransactionId::new(value).expect("benchmark transaction IDs are non-zero")
}

fn draft(payload_byte: u8) -> ObjectDraft {
    ObjectDraft::new(
        ObjectType::new("benchmark.object").expect("benchmark type is valid"),
        vec![payload_byte; 128],
    )
}

fn build_state(object_count: usize) -> DatabaseState {
    let state = DatabaseState::empty();
    let transaction =
        (0..object_count).fold(begin(&state, transaction_id(1)), |transaction, index| {
            let payload_byte = u8::try_from(index % 256).expect("remainder fits u8");
            put(&state, transaction, object_id(index), draft(payload_byte))
                .expect("fixture object IDs are unique")
        });
    let CommitDecision::Planned(plan) = plan_commit(&state, &transaction) else {
        panic!("fixture graph is valid")
    };
    apply_commit(&state, plan)
        .expect("fixture plan uses its exact base")
        .into_state()
}

fn benchmark_snapshot_validation(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group("canonical/snapshot_validation_and_put");
    for object_count in [1, 100, 10_000] {
        let state = build_state(object_count);
        group.bench_with_input(
            BenchmarkId::from_parameter(object_count),
            &object_count,
            |bencher, _| {
                bencher.iter(|| {
                    put(
                        std::hint::black_box(&state),
                        begin(&state, transaction_id(2)),
                        object_id(object_count),
                        draft(42),
                    )
                });
            },
        );
    }
    group.finish();
}

fn benchmark_commit_planning(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group("canonical/plan_single_update");
    for object_count in [1, 100, 10_000] {
        let state = build_state(object_count);
        let transaction = put(
            &state,
            begin(&state, transaction_id(2)),
            object_id(object_count / 2),
            draft(42),
        )
        .expect("fixture update uses the exact snapshot");
        group.throughput(Throughput::Elements(
            u64::try_from(object_count).expect("benchmark size fits u64"),
        ));
        group.bench_with_input(
            BenchmarkId::from_parameter(object_count),
            &object_count,
            |bencher, _| {
                bencher.iter(|| {
                    plan_commit(
                        std::hint::black_box(&state),
                        std::hint::black_box(&transaction),
                    )
                });
            },
        );
    }
    group.finish();
}

criterion_group!(
    benches,
    benchmark_snapshot_validation,
    benchmark_commit_planning
);
criterion_main!(benches);
