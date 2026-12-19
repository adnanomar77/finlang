use crate::patterns::Transaction;
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordIssue {
    MissingField(String),
    DuplicateTransaction(String),
    InvalidAmount(String),
    AmbiguousFormat(String),
    InvalidUnicode(String),
}
pub fn validate_records(records: &[Transaction]) -> Vec<RecordIssue> {
    let mut out = Vec::new();
    let mut ids = std::collections::HashSet::new();
    for r in records {
        if r.id.is_empty() {
            out.push(RecordIssue::MissingField("id".into()));
        }
        if r.merchant.is_empty() {
            out.push(RecordIssue::MissingField("merchant".into()));
        }
        if !ids.insert(r.id.clone()) {
            out.push(RecordIssue::DuplicateTransaction(r.id.clone()));
        }
        if r.amount < 0 {
            out.push(RecordIssue::InvalidAmount(r.id.clone()));
        }
        if r.merchant.chars().any(|c| c == '\u{fffd}') {
            out.push(RecordIssue::InvalidUnicode(r.id.clone()));
        }
    }
    out
}
pub fn parse_amount_strict(s: &str) -> Result<i128, RecordIssue> {
    if s.contains(',') || s.trim() != s {
        return Err(RecordIssue::AmbiguousFormat(s.into()));
    }
    s.parse().map_err(|_| RecordIssue::InvalidAmount(s.into()))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicate_and_ambiguous_are_rejected() {
        let r = Transaction {
            id: "x".into(),
            merchant: "m".into(),
            merchant_id: None,
            amount: 1,
            currency: "USD".into(),
            date: None,
            category: None,
            flags: vec![],
            excluded: false,
        };
        assert!(matches!(validate_records(&[r.clone(),r]),v if v.len()==1));
        assert!(parse_amount_strict("1,000").is_err());
    }
}
