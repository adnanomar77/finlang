use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq)]
pub struct Transaction {
    pub id: String,
    pub merchant: String,
    pub merchant_id: Option<String>,
    pub amount: i128,
    pub currency: String,
    pub date: Option<String>,
    pub category: Option<String>,
    pub flags: Vec<String>,
    pub excluded: bool,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatternKind {
    Unclassified,
    Similar,
    PossibleDuplicate,
    UnusualAmount,
    MerchantNameVariation,
    UnmatchedRule,
    DistributionShift,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alert {
    pub kind: PatternKind,
    pub transaction_ids: Vec<String>,
    pub message: String,
    pub confidence_basis: String,
}
fn normalized(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect()
}
fn alert(kind: PatternKind, ids: Vec<String>, message: &str, basis: &str) -> Alert {
    Alert {
        kind,
        transaction_ids: ids,
        message: message.into(),
        confidence_basis: basis.into(),
    }
}

pub fn analyze(transactions: &[Transaction], known_rule_ids: &[String]) -> Vec<Alert> {
    let mut out = Vec::new();
    for t in transactions {
        if t.category.is_none() {
            out.push(alert(
                PatternKind::Unclassified,
                vec![t.id.clone()],
                "transaction is not classified",
                "missing category",
            ));
        }
        if !known_rule_ids
            .iter()
            .any(|r| t.merchant.to_lowercase().contains(&r.to_lowercase()))
        {
            out.push(alert(
                PatternKind::UnmatchedRule,
                vec![t.id.clone()],
                "no configured rule matched merchant",
                "rule coverage",
            ));
        }
    }
    for (i, a) in transactions.iter().enumerate() {
        for b in transactions.iter().skip(i + 1) {
            let same_merchant = match (&a.merchant_id, &b.merchant_id) {
                (Some(x), Some(y)) => x == y,
                _ => normalized(&a.merchant) == normalized(&b.merchant),
            };
            if a.amount == b.amount && a.currency == b.currency && a.date == b.date && same_merchant
            {
                out.push(alert(
                    PatternKind::PossibleDuplicate,
                    vec![a.id.clone(), b.id.clone()],
                    "possible duplicate; requires review",
                    "same merchant identity, amount, currency and date",
                ));
            }
            if a.amount == b.amount && a.category.is_some() && a.category == b.category {
                out.push(alert(
                    PatternKind::Similar,
                    vec![a.id.clone(), b.id.clone()],
                    "similar transactions detected",
                    "same amount and category",
                ));
            }
        }
    }
    let mut merchants: HashMap<String, Vec<(String, String)>> = HashMap::new();
    let mut amounts: HashMap<String, Vec<(String, i128)>> = HashMap::new();
    for t in transactions {
        let key = normalized(&t.merchant);
        merchants
            .entry(key.clone())
            .or_default()
            .push((t.id.clone(), t.merchant.clone()));
        amounts
            .entry(key)
            .or_default()
            .push((t.id.clone(), t.amount));
    }
    for (key, vals) in merchants {
        let names: HashSet<_> = vals.iter().map(|(_, n)| n).collect();
        if names.len() > 1 {
            out.push(alert(
                PatternKind::MerchantNameVariation,
                vals.iter().map(|(id, _)| id.clone()).collect(),
                "merchant spelling variants detected",
                "same normalized merchant identity",
            ));
        }
        if let Some(xs) = amounts.get(&key) {
            if xs.len() > 2 {
                if let Some(sum) = xs.iter().try_fold(0i128, |s, (_, v)| s.checked_add(*v)) {
                    let avg = sum / xs.len() as i128;
                    let unusual = xs.iter().any(|(_, v)| {
                        v.checked_sub(avg)
                            .and_then(|d| d.checked_abs())
                            .and_then(|d| {
                                avg.checked_abs()
                                    .and_then(|a| a.checked_mul(3).map(|m| d > m))
                            })
                            .unwrap_or(false)
                    });
                    if unusual {
                        out.push(alert(
                            PatternKind::UnusualAmount,
                            xs.iter().map(|(id, _)| id.clone()).collect(),
                            "unusual amount deviation detected",
                            "checked rule-based deviation indicator",
                        ));
                    }
                }
            }
        }
    }
    if transactions.len() >= 4 {
        // Canonical ordering makes the descriptive comparison independent of input order.
        let mut ordered: Vec<&Transaction> = transactions.iter().collect();
        ordered.sort_by(|a, b| a.id.cmp(&b.id));
        let mid = ordered.len() / 2;
        let mut before: HashMap<String, usize> = HashMap::new();
        let mut after: HashMap<String, usize> = HashMap::new();
        for t in &ordered[..mid] {
            if let Some(c) = &t.category {
                *before.entry(c.clone()).or_default() += 1;
            }
        }
        for t in &ordered[mid..] {
            if let Some(c) = &t.category {
                *after.entry(c.clone()).or_default() += 1;
            }
        }
        let categories: HashSet<String> = before.keys().chain(after.keys()).cloned().collect();
        for c in categories {
            let a = *before.get(&c).unwrap_or(&0);
            let b = *after.get(&c).unwrap_or(&0);
            if (a == 0 && b > 0) || (b == 0 && a > 0) || a.abs_diff(b) * 2 > transactions.len() {
                out.push(alert(
                    PatternKind::DistributionShift,
                    transactions
                        .iter()
                        .filter(|t| t.category.as_ref() == Some(&c))
                        .map(|t| t.id.clone())
                        .collect(),
                    "category distribution shifted between input halves",
                    "descriptive distribution comparison",
                ));
                break;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detects_declared_patterns() {
        let ts = vec![
            Transaction {
                id: "1".into(),
                merchant: "ACME Ltd".into(),
                merchant_id: None,
                amount: 10,
                currency: "USD".into(),
                date: Some("2027-01-01".into()),
                category: Some("A".into()),
                flags: vec![],
                excluded: false,
            },
            Transaction {
                id: "2".into(),
                merchant: "Acme, Ltd.".into(),
                merchant_id: None,
                amount: 10,
                currency: "USD".into(),
                date: Some("2027-01-02".into()),
                category: Some("A".into()),
                flags: vec![],
                excluded: false,
            },
            Transaction {
                id: "3".into(),
                merchant: "ACME LTD".into(),
                merchant_id: None,
                amount: 10,
                currency: "USD".into(),
                date: Some("2027-01-03".into()),
                category: Some("A".into()),
                flags: vec![],
                excluded: false,
            },
            Transaction {
                id: "4".into(),
                merchant: "Other".into(),
                merchant_id: None,
                amount: 10,
                currency: "USD".into(),
                date: Some("2027-01-04".into()),
                category: Some("B".into()),
                flags: vec![],
                excluded: false,
            },
        ];
        let a = analyze(&ts, &[]);
        assert!(a
            .iter()
            .any(|x| x.kind == PatternKind::MerchantNameVariation));
        assert!(a.iter().any(|x| x.kind == PatternKind::Similar));
        assert!(a.iter().any(|x| x.kind == PatternKind::DistributionShift));
    }
    #[test]
    fn alerts_are_not_fraud_verdicts() {
        let a = analyze(
            &[Transaction {
                id: "1".into(),
                merchant: "Shop".into(),
                merchant_id: None,
                amount: 10,
                currency: "USD".into(),
                date: None,
                category: None,
                flags: vec![],
                excluded: false,
            }],
            &[],
        );
        assert!(a.iter().any(|x| x.kind == PatternKind::Unclassified));
    }
}
