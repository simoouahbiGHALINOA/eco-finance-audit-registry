use eco_finance_audit_registry::{AuditRegistry, PortfolioAuditEvent, PortfolioOperation};

fn main() {
    let mut registry = AuditRegistry::default();
    let sample_event = PortfolioAuditEvent {
        event_id: "sample-001".into(),
        portfolio_id: "sample-portfolio".into(),
        effective_date: "2026-05-04".into(),
        operation: PortfolioOperation::PositionsReconciled,
    };
    match registry.record(sample_event) {
        Ok(record) => println!(
            "Synthetic portfolio audit record: sequence={} event={:?} verified={}",
            record.sequence,
            record.event,
            registry.verify()
        ),
        Err(error) => {
            eprintln!("audit record rejected: {error:?}");
            std::process::exit(1);
        }
    }
}
