use std::collections::HashMap;
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Predicate {
    Any,
    Category(String),
    MerchantContains(String),
    AmountBetween { i128_min: i128, i128_max: i128 },
    Currency(String),
    And(Vec<Predicate>),
    Or(Vec<Predicate>),
    Not(Box<Predicate>),
    Never,
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Constraint {
    category: Option<String>,
    currency: Option<String>,
    merchant: Option<String>,
    min: Option<i128>,
    max: Option<i128>,
    impossible: bool,
}
impl Constraint {
    fn merge(mut self, o: Self) -> Self {
        if let (Some(a), Some(b)) = (&self.category, &o.category) {
            if a != b {
                self.impossible = true
            }
        } else if self.category.is_none() {
            self.category = o.category.clone()
        }
        if let (Some(a), Some(b)) = (&self.currency, &o.currency) {
            if a != b {
                self.impossible = true
            }
        } else if self.currency.is_none() {
            self.currency = o.currency.clone()
        }
        if let (Some(a), Some(b)) = (&self.merchant, &o.merchant) {
            if !a.to_lowercase().contains(&b.to_lowercase())
                && !b.to_lowercase().contains(&a.to_lowercase())
            {
                self.impossible = true
            }
        } else if self.merchant.is_none() {
            self.merchant = o.merchant.clone()
        }
        self.min = match (self.min, o.min) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (a, b) => a.or(b),
        };
        self.max = match (self.max, o.max) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        if let (Some(a), Some(b)) = (self.min, self.max) {
            if a > b {
                self.impossible = true
            }
        }
        self
    }
    fn covers(&self, other: &Self) -> bool {
        if self.impossible {
            return false;
        }
        if let Some(x) = &self.category {
            if other.category.as_ref() != Some(x) {
                return false;
            }
        }
        if let Some(x) = &self.currency {
            if other.currency.as_ref() != Some(x) {
                return false;
            }
        }
        if let Some(x) = &self.merchant {
            if other
                .merchant
                .as_ref()
                .map(|y| y.to_lowercase().contains(&x.to_lowercase()))
                != Some(true)
            {
                return false;
            }
        }
        if let Some(x) = self.min {
            if other.min.map(|y| x <= y) != Some(true) {
                return false;
            }
        }
        if let Some(x) = self.max {
            if other.max.map(|y| x >= y) != Some(true) {
                return false;
            }
        }
        true
    }
}
impl Predicate {
    pub fn is_broad(&self) -> bool {
        matches!(self, Self::Any)
    }
    pub fn impossible(&self) -> bool {
        self.dnf().iter().all(|x| x.impossible)
    }
    fn dnf(&self) -> Vec<Constraint> {
        match self {
            Self::Any => vec![Constraint::default()],
            Self::Never => vec![Constraint {
                impossible: true,
                ..Default::default()
            }],
            Self::Category(x) => vec![Constraint {
                category: Some(x.clone()),
                ..Default::default()
            }],
            Self::Currency(x) => vec![Constraint {
                currency: Some(x.clone()),
                ..Default::default()
            }],
            Self::MerchantContains(x) => vec![Constraint {
                merchant: Some(x.clone()),
                ..Default::default()
            }],
            Self::AmountBetween {
                i128_min: a,
                i128_max: b,
            } => vec![Constraint {
                min: Some(*a),
                max: Some(*b),
                ..Default::default()
            }],
            Self::And(xs) => {
                let mut out = vec![Constraint::default()];
                for x in xs {
                    let mut next = Vec::new();
                    for a in out {
                        for b in x.dnf() {
                            next.push(a.clone().merge(b));
                        }
                    }
                    out = next;
                }
                out
            }
            Self::Or(xs) => xs.iter().flat_map(|x| x.dnf()).collect(),
            Self::Not(x) => match x.as_ref() {
                Self::Any => vec![Constraint {
                    impossible: true,
                    ..Default::default()
                }],
                Self::Never => vec![Constraint::default()],
                _ => vec![Constraint::default()],
            },
        }
    }
    pub fn overlaps(&self, o: &Self) -> bool {
        self.dnf()
            .into_iter()
            .any(|a| o.dnf().into_iter().any(|b| !a.clone().merge(b).impossible))
    }
    pub fn covers(&self, o: &Self) -> bool {
        o.dnf()
            .iter()
            .all(|b| self.dnf().iter().any(|a| a.covers(b)))
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    SetCategory(String),
    AddFlag(String),
    Exclude,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub id: String,
    pub priority: i32,
    pub exception: bool,
    pub predicate: Predicate,
    pub actions: Vec<Action>,
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ValidationReport {
    pub total: usize,
    pub valid: usize,
    pub conflicts: Vec<(String, String)>,
    pub duplicates: Vec<(String, String)>,
    pub shadowing: Vec<(String, String)>,
    pub unreachable: Vec<String>,
    pub overly_broad: Vec<String>,
    pub impossible: Vec<String>,
}
impl ValidationReport {
    pub fn has_critical_errors(&self) -> bool {
        !self.impossible.is_empty() || !self.duplicates.is_empty()
    }
    pub fn status(&self) -> &'static str {
        if self.has_critical_errors() {
            "ERRORS FOUND"
        } else if !self.conflicts.is_empty()
            || !self.shadowing.is_empty()
            || !self.unreachable.is_empty()
            || !self.overly_broad.is_empty()
        {
            "WARNINGS FOUND"
        } else {
            "VALID"
        }
    }
    pub fn render(&self) -> String {
        format!("Rules Validation\nTotal Rules: {}\nValid Rules: {}\nConflicting Rules: {}\nDuplicate Rules: {}\nShadowing Pairs: {}\nUnreachable Rules: {}\nOverly Broad Rules: {}\nImpossible Rules: {}\nStatus: {}",self.total,self.valid,self.conflicts.len(),self.duplicates.len(),self.shadowing.len(),self.unreachable.len(),self.overly_broad.len(),self.impossible.len(),self.status())
    }
}
pub fn validate_rules(rules: &[Rule]) -> ValidationReport {
    let mut r = ValidationReport {
        total: rules.len(),
        ..Default::default()
    };
    let mut seen = HashMap::new();
    for x in rules {
        if x.predicate.impossible() {
            r.impossible.push(x.id.clone())
        }
        if x.predicate.is_broad() {
            r.overly_broad.push(x.id.clone())
        }
        let sig = format!("{:?}|{:?}", x.predicate, x.actions);
        if let Some(old) = seen.insert(sig, x.id.clone()) {
            r.duplicates.push((old, x.id.clone()))
        }
    }
    for (i, a) in rules.iter().enumerate() {
        for b in rules.iter().skip(i + 1) {
            if a.predicate.overlaps(&b.predicate) {
                if a.priority == b.priority
                    && !a.exception
                    && !b.exception
                    && a.actions != b.actions
                {
                    r.conflicts.push((a.id.clone(), b.id.clone()))
                }
                if a.priority > b.priority && !a.exception {
                    if a.predicate.covers(&b.predicate) {
                        r.unreachable.push(b.id.clone())
                    } else {
                        r.shadowing.push((a.id.clone(), b.id.clone()))
                    }
                }
            }
        }
    }
    r.valid = r
        .total
        .saturating_sub(r.impossible.len())
        .saturating_sub(r.duplicates.len());
    r.unreachable.sort();
    r.unreachable.dedup();
    r
}
#[cfg(test)]
mod tests {
    use super::*;
    fn r(id: &str, p: Predicate, pri: i32, a: Action) -> Rule {
        Rule {
            id: id.into(),
            priority: pri,
            exception: false,
            predicate: p,
            actions: vec![a],
        }
    }
    #[test]
    fn distinguishes_partial_overlap() {
        let x = validate_rules(&[
            r(
                "high",
                Predicate::AmountBetween {
                    i128_min: 0,
                    i128_max: 100,
                },
                20,
                Action::SetCategory("X".into()),
            ),
            r(
                "low",
                Predicate::And(vec![Predicate::AmountBetween {
                    i128_min: 50,
                    i128_max: 150,
                }]),
                10,
                Action::SetCategory("Y".into()),
            ),
        ]);
        assert!(!x.shadowing.is_empty());
        assert!(x.unreachable.is_empty());
    }
    #[test]
    fn detects_full_shadowing_and_conflict() {
        let x = validate_rules(&[
            r("high", Predicate::Any, 20, Action::SetCategory("X".into())),
            r(
                "low",
                Predicate::Category("A".into()),
                10,
                Action::SetCategory("Y".into()),
            ),
            r(
                "same",
                Predicate::Category("A".into()),
                10,
                Action::SetCategory("Z".into()),
            ),
        ]);
        assert!(!x.unreachable.is_empty());
        assert!(!x.conflicts.is_empty());
    }
}
