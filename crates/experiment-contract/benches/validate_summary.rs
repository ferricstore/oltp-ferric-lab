use criterion::{Criterion, criterion_group, criterion_main};
use oltp_lab_experiment_contract::{
    Disposition, EvidenceClass, OutcomeCounts, RunSummary, validate_summary,
};

fn valid_summary() -> RunSummary {
    RunSummary {
        run_id: "SM-01-benchmark".to_owned(),
        evidence_class: EvidenceClass::LocalCorrectness,
        disposition: Disposition::PassLocal,
        scheduled: 1_000_000,
        outcomes: OutcomeCounts {
            committed: 990_000,
            conflicted: 10_000,
            ..OutcomeCounts::default()
        },
        safety_violations: 0,
        canonical_state_root_verified: true,
    }
}

fn benchmark_validation(criterion: &mut Criterion) {
    let summary = valid_summary();

    criterion.bench_function("experiment_contract/validate_summary", |bencher| {
        bencher.iter(|| validate_summary(std::hint::black_box(&summary)));
    });
}

criterion_group!(benches, benchmark_validation);
criterion_main!(benches);
