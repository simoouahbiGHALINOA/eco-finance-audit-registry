#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortfolioOperation {
    PositionsReconciled,
    CashActivityRecorded,
    StatementPrepared,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortfolioAuditEvent {
    pub event_id: String,
    pub portfolio_id: String,
    pub effective_date: String,
    pub operation: PortfolioOperation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditRecord {
    pub sequence: u64,
    pub event: PortfolioAuditEvent,
}

#[derive(Debug, Default)]
pub struct AuditRegistry {
    records: Vec<AuditRecord>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum RegistryError {
    EmptyId,
    InvalidDate,
    DuplicateEventId,
}

impl AuditRegistry {
    pub fn record(&mut self, event: PortfolioAuditEvent) -> Result<AuditRecord, RegistryError> {
        let event = PortfolioAuditEvent {
            event_id: event.event_id.trim().to_owned(),
            portfolio_id: event.portfolio_id.trim().to_owned(),
            effective_date: event.effective_date,
            operation: event.operation,
        };
        validate_event(&event)?;
        if self
            .records
            .iter()
            .any(|record| record.event.event_id == event.event_id)
        {
            return Err(RegistryError::DuplicateEventId);
        }
        let record = AuditRecord {
            sequence: self.records.len() as u64 + 1,
            event,
        };
        self.records.push(record.clone());
        Ok(record)
    }

    pub fn history(&self) -> &[AuditRecord] {
        &self.records
    }

    pub fn verify(&self) -> bool {
        let mut event_ids = std::collections::BTreeSet::new();
        self.records.iter().enumerate().all(|(index, record)| {
            record.sequence == index as u64 + 1
                && validate_event(&record.event).is_ok()
                && event_ids.insert(record.event.event_id.as_str())
        })
    }
}

fn validate_event(event: &PortfolioAuditEvent) -> Result<(), RegistryError> {
    if event.event_id.trim().is_empty() || event.portfolio_id.trim().is_empty() {
        return Err(RegistryError::EmptyId);
    }
    if !valid_iso_date(&event.effective_date) {
        return Err(RegistryError::InvalidDate);
    }
    Ok(())
}

fn valid_iso_date(value: &str) -> bool {
    let Some((year, remainder)) = value.split_once('-') else {
        return false;
    };
    let Some((month, day)) = remainder.split_once('-') else {
        return false;
    };
    if year.len() != 4 || month.len() != 2 || day.len() != 2 {
        return false;
    }
    let (Ok(year), Ok(month), Ok(day)) = (
        year.parse::<i32>(),
        month.parse::<u32>(),
        day.parse::<u32>(),
    ) else {
        return false;
    };
    if year < 1 {
        return false;
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    day > 0 && day <= max_day
}

#[cfg(test)]
mod tests {
    use super::{AuditRegistry, PortfolioAuditEvent, PortfolioOperation, RegistryError};

    fn event(id: &str, operation: PortfolioOperation) -> PortfolioAuditEvent {
        PortfolioAuditEvent {
            event_id: id.into(),
            portfolio_id: "sample-portfolio".into(),
            effective_date: "2026-05-04".into(),
            operation,
        }
    }

    #[test]
    fn records_synthetic_portfolio_operations_in_order() {
        let mut registry = AuditRegistry::default();
        let first = registry
            .record(event("sample-001", PortfolioOperation::PositionsReconciled))
            .expect("valid event");
        let second = registry
            .record(event("sample-002", PortfolioOperation::StatementPrepared))
            .expect("valid event");
        assert_eq!((first.sequence, second.sequence), (1, 2));
        assert_eq!(registry.history().len(), 2);
        assert!(registry.verify());
    }

    #[test]
    fn rejects_duplicates_blank_ids_and_invalid_calendar_dates() {
        let mut registry = AuditRegistry::default();
        registry
            .record(event(
                "sample-001",
                PortfolioOperation::CashActivityRecorded,
            ))
            .expect("valid event");
        assert_eq!(
            registry.record(event(
                "sample-001",
                PortfolioOperation::CashActivityRecorded
            )),
            Err(RegistryError::DuplicateEventId)
        );
        assert_eq!(
            registry.record(event(
                " sample-001 ",
                PortfolioOperation::CashActivityRecorded
            )),
            Err(RegistryError::DuplicateEventId)
        );
        let mut blank = event("sample-002", PortfolioOperation::CashActivityRecorded);
        blank.portfolio_id = " ".into();
        assert_eq!(registry.record(blank), Err(RegistryError::EmptyId));
        let mut invalid_date = event("sample-003", PortfolioOperation::StatementPrepared);
        invalid_date.effective_date = "2026-02-29".into();
        assert_eq!(
            registry.record(invalid_date),
            Err(RegistryError::InvalidDate)
        );
        assert_eq!(registry.history().len(), 1);
        assert!(registry.verify());
    }
}
