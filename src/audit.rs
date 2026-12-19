use sha2::{Digest, Sha256};
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}
pub fn sha256(data: &str) -> String {
    hex(&Sha256::digest(data.as_bytes()))
}
fn field(out: &mut String, name: &str, value: &str) {
    out.push_str(name);
    out.push(':');
    out.push_str(&value.len().to_string());
    out.push(':');
    out.push_str(value);
    out.push('|');
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecisionExplanation {
    pub transaction_id: String,
    pub category: String,
    pub reason_rule: String,
    pub matched_conditions: Vec<String>,
    pub applied_actions: Vec<String>,
    pub previous_category: Option<String>,
    pub final_category: String,
}
impl DecisionExplanation {
    pub fn render(&self) -> String {
        format!("Transaction ID: {}\nDecision:\nCategory = {}\nReason:\nRule: {}\nMatched Conditions:\n{}\nApplied Actions:\n{}\nPrevious Category:\n{}\nFinal Category:\n{}", self.transaction_id,self.category,self.reason_rule,self.matched_conditions.iter().map(|x|format!("- {}",x)).collect::<Vec<_>>().join("\n"),self.applied_actions.iter().map(|x|format!("- {}",x)).collect::<Vec<_>>().join("\n"),self.previous_category.as_deref().unwrap_or("None"),self.final_category)
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditRecord {
    pub format_version: u16,
    pub previous_hash: Option<String>,
    pub rules_version: String,
    pub rules_hash: String,
    pub input_hash: String,
    pub engine_version: String,
    pub locale: String,
    pub executed_at: String,
    pub decision_rule: String,
    pub changes: Vec<String>,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
    pub output_hash: String,
    pub record_hash: String,
}
impl AuditRecord {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        rules: &str,
        input: &str,
        engine: &str,
        locale: &str,
        executed_at: &str,
        decision_rule: &str,
        changes: Vec<String>,
        warnings: Vec<String>,
        errors: Vec<String>,
        output: &str,
    ) -> Self {
        Self::with_previous(
            None,
            rules,
            input,
            engine,
            locale,
            executed_at,
            decision_rule,
            changes,
            warnings,
            errors,
            output,
        )
    }
    #[allow(clippy::too_many_arguments)]
    pub fn with_previous(
        previous_hash: Option<String>,
        rules: &str,
        input: &str,
        engine: &str,
        locale: &str,
        executed_at: &str,
        decision_rule: &str,
        changes: Vec<String>,
        warnings: Vec<String>,
        errors: Vec<String>,
        output: &str,
    ) -> Self {
        let mut x = Self {
            format_version: 1,
            previous_hash,
            rules_version: rules.into(),
            rules_hash: sha256(rules),
            input_hash: sha256(input),
            engine_version: engine.into(),
            locale: locale.into(),
            executed_at: executed_at.into(),
            decision_rule: decision_rule.into(),
            changes,
            warnings,
            errors,
            output_hash: sha256(output),
            record_hash: String::new(),
        };
        x.record_hash = sha256(&x.canonical_payload());
        x
    }
    fn canonical_payload(&self) -> String {
        let mut s = String::new();
        field(&mut s, "format_version", &self.format_version.to_string());
        field(
            &mut s,
            "previous_hash",
            self.previous_hash.as_deref().unwrap_or(""),
        );
        field(&mut s, "rules_version", &self.rules_version);
        field(&mut s, "rules_hash", &self.rules_hash);
        field(&mut s, "input_hash", &self.input_hash);
        field(&mut s, "engine_version", &self.engine_version);
        field(&mut s, "locale", &self.locale);
        field(&mut s, "executed_at", &self.executed_at);
        field(&mut s, "decision_rule", &self.decision_rule);
        for (kind, items) in [
            ("change", &self.changes),
            ("warning", &self.warnings),
            ("error", &self.errors),
        ] {
            for item in items {
                field(&mut s, kind, item);
            }
        }
        field(&mut s, "output_hash", &self.output_hash);
        s
    }
    pub fn verify_integrity(&self) -> bool {
        self.record_hash == sha256(&self.canonical_payload())
    }
    pub fn render_report(&self) -> String {
        format!("FinLang Audit Report\nFormat Version: {}\nPrevious Record: {}\nRules Version: {}\nRules SHA-256: {}\nInput SHA-256: {}\nEngine: {}\nLocale: {}\nExecuted At: {}\nDecision Rule: {}\nChanges: {}\nWarnings: {}\nErrors: {}\nOutput SHA-256: {}\nRecord SHA-256: {}",self.format_version,self.previous_hash.as_deref().unwrap_or("None"),self.rules_version,self.rules_hash,self.input_hash,self.engine_version,self.locale,self.executed_at,self.decision_rule,self.changes.len(),self.warnings.len(),self.errors.len(),self.output_hash,self.record_hash)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn audit_is_reproducible() {
        let a = AuditRecord::new(
            "v1",
            "input",
            "e",
            "en-US",
            "2027-01-01T00:00:00+00:00",
            "r",
            vec!["x".into()],
            vec![],
            vec![],
            "out",
        );
        assert!(a.verify_integrity());
        assert_eq!(a.rules_hash, sha256("v1"));
        let mut tampered = a.clone();
        tampered.locale = "ar-SA".into();
        assert!(!tampered.verify_integrity());
    }
    #[test]
    fn audit_chain_is_explicit() {
        let a = AuditRecord::new("v1", "i", "e", "en", "t", "r", vec![], vec![], vec![], "o");
        let b = AuditRecord::with_previous(
            Some(a.record_hash.clone()),
            "v1",
            "i2",
            "e",
            "en",
            "t2",
            "r2",
            vec![],
            vec![],
            vec![],
            "o2",
        );
        assert_eq!(b.previous_hash, Some(a.record_hash));
        assert!(b.verify_integrity());
    }
}
