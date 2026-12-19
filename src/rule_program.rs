use crate::{
    audit::{AuditRecord, DecisionExplanation},
    patterns::Transaction,
    rules::{validate_rules, Action, Predicate, Rule, ValidationReport},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleProgram {
    pub version: String,
    pub rules: Vec<Rule>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleDiagnostic {
    pub line: usize,
    pub column: usize,
    pub message: String,
    pub suggestion: Option<String>,
}
impl std::fmt::Display for RuleDiagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "rules:{}:{}: {}{}",
            self.line,
            self.column,
            self.message,
            self.suggestion
                .as_ref()
                .map(|x| format!("; suggestion: {}", x))
                .unwrap_or_default()
        )
    }
}
fn err(line: usize, col: usize, msg: &str, s: Option<&str>) -> RuleDiagnostic {
    RuleDiagnostic {
        line,
        column: col,
        message: msg.into(),
        suggestion: s.map(str::to_string),
    }
}
fn parse_i128(s: &str, line: usize) -> Result<i128, RuleDiagnostic> {
    s.parse().map_err(|_| {
        err(
            line,
            1,
            "invalid integer",
            Some("use a signed base-10 integer without separators"),
        )
    })
}
fn tokenize(line: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    for c in line.chars() {
        match c {
            '"' => quoted = !quoted,
            '(' | ')' if !quoted => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
                out.push(c.to_string());
            }
            c if c.is_whitespace() && !quoted => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if quoted {
        return Err("unterminated quoted string".into());
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    Ok(out)
}
fn parse_condition(t: &[&str], line: usize) -> Result<Predicate, RuleDiagnostic> {
    if t.is_empty() {
        return Err(err(line, 1, "empty condition", None));
    }
    let mut balance = 0i32;
    for x in t {
        if *x == "(" {
            balance += 1;
        }
        if *x == ")" {
            balance -= 1;
            if balance < 0 {
                return Err(err(line, 1, "unexpected closing parenthesis", None));
            }
        }
    }
    if balance != 0 {
        return Err(err(
            line,
            1,
            "unbalanced parentheses",
            Some("close every opening parenthesis"),
        ));
    }
    if t[0] == "(" && t.last() == Some(&")") {
        return parse_condition(&t[1..t.len() - 1], line);
    }
    let mut depth: usize = 0;
    for (i, x) in t.iter().enumerate() {
        match *x {
            "(" => depth += 1,
            ")" => depth = depth.saturating_sub(1),
            "or" if depth == 0 => {
                return Ok(Predicate::Or(vec![
                    parse_condition(&t[..i], line)?,
                    parse_condition(&t[i + 1..], line)?,
                ]))
            }
            _ => {}
        }
    }
    depth = 0;
    for (i, x) in t.iter().enumerate() {
        match *x {
            "(" => depth += 1,
            ")" => depth = depth.saturating_sub(1),
            "and" if depth == 0 => {
                return Ok(Predicate::And(vec![
                    parse_condition(&t[..i], line)?,
                    parse_condition(&t[i + 1..], line)?,
                ]))
            }
            _ => {}
        }
    }
    if t[0] == "not" {
        return Ok(Predicate::Not(Box::new(parse_condition(&t[1..], line)?)));
    }
    match t[0]{"merchant" if t.len()==3&&t[1]=="contains"=>Ok(Predicate::MerchantContains(t[2].into())),"amount" if t.len()==4&&t[1]=="between"=>Ok(Predicate::AmountBetween{i128_min:parse_i128(t[2],line)?,i128_max:parse_i128(t[3],line)?}),"currency" if t.len()==2=>Ok(Predicate::Currency(t[1].into())),"category" if t.len()==2=>Ok(Predicate::Category(t[1].into())),_=>Err(err(line,1,"invalid condition",Some("use merchant contains \"text\", amount between MIN MAX, currency CODE, category NAME, and/or/not")))}
}
/// Strict grammar, one rule per line:
/// rule ID priority N when merchant contains TEXT [and amount between MIN MAX] then category NAME [and flag NAME]
pub fn parse_program(source: &str) -> Result<RuleProgram, Vec<RuleDiagnostic>> {
    let mut rules = Vec::new();
    let mut ds = Vec::new();
    let mut version = "1".to_string();
    for (line_no, raw) in source.lines().enumerate() {
        let line_no = line_no + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if let Some(v) = line.strip_prefix("version ") {
            if v.trim().is_empty() {
                ds.push(err(line_no, 1, "version cannot be empty", None))
            } else {
                version = v.trim().to_string()
            }
            continue;
        }
        let words = match tokenize(line) {
            Ok(x) => x,
            Err(e) => {
                ds.push(err(line_no, 1, &e, None));
                continue;
            }
        };
        let t: Vec<&str> = words.iter().map(String::as_str).collect();
        if t.len() < 9 || t[0] != "rule" {
            ds.push(err(
                line_no,
                1,
                "expected: rule ID priority N when ... then ...",
                Some("write one complete rule per line"),
            ));
            continue;
        }
        let id = t[1].to_string();
        if !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            ds.push(err(
                line_no,
                6,
                "invalid rule identifier",
                Some("use ASCII letters, digits, '_' or '-'"),
            ));
            continue;
        }
        if t[2] != "priority" {
            ds.push(err(line_no, 1, "expected 'priority'", None));
            continue;
        }
        let priority = match parse_i128(t[3], line_no).and_then(|x| {
            i32::try_from(x).map_err(|_| err(line_no, 1, "priority out of range", None))
        }) {
            Ok(x) => x,
            Err(e) => {
                ds.push(e);
                continue;
            }
        };
        if t[4] != "when" {
            ds.push(err(line_no, 1, "expected 'when'", None));
            continue;
        }
        let then = t.iter().position(|x| *x == "then");
        let Some(then) = then else {
            ds.push(err(
                line_no,
                1,
                "missing 'then'",
                Some("finish conditions with then"),
            ));
            continue;
        };
        if then <= 5 {
            ds.push(err(line_no, 1, "at least one condition is required", None));
            continue;
        }
        let predicate = match parse_condition(&t[5..then], line_no) {
            Ok(x) => x,
            Err(e) => {
                ds.push(e);
                continue;
            }
        };
        if then + 1 >= t.len() {
            ds.push(err(line_no, 1, "at least one action is required", None));
            continue;
        }
        let mut actions = Vec::new();
        let a = &t[then + 1..];
        let mut j = 0;
        while j < a.len() {
            match a[j] {
                "category" => {
                    if j + 1 >= a.len() {
                        ds.push(err(line_no, 1, "category requires a name", None));
                        break;
                    }
                    actions.push(Action::SetCategory(a[j + 1].to_string()));
                    j += 2
                }
                "flag" => {
                    if j + 1 >= a.len() {
                        ds.push(err(line_no, 1, "flag requires a name", None));
                        break;
                    }
                    actions.push(Action::AddFlag(a[j + 1].to_string()));
                    j += 2
                }
                "exclude" => {
                    actions.push(Action::Exclude);
                    j += 1
                }
                "and" => j += 1,
                x => {
                    ds.push(err(
                        line_no,
                        1,
                        &format!("unknown action '{}'; expected category, flag or exclude", x),
                        None,
                    ));
                    break;
                }
            }
        }
        if !ds.is_empty() && ds.last().map(|d| d.line == line_no).unwrap_or(false) {
            continue;
        }
        rules.push(Rule {
            id,
            priority,
            exception: false,
            predicate,
            actions,
        });
    }
    if ds.is_empty() {
        Ok(RuleProgram { version, rules })
    } else {
        Err(ds)
    }
}
fn matches(p: &Predicate, t: &Transaction) -> bool {
    match p {
        Predicate::Any => true,
        Predicate::Never => false,
        Predicate::MerchantContains(x) => t.merchant.to_lowercase().contains(&x.to_lowercase()),
        Predicate::AmountBetween {
            i128_min: a,
            i128_max: b,
        } => t.amount >= *a && t.amount <= *b,
        Predicate::And(xs) => xs.iter().all(|x| matches(x, t)),
        Predicate::Or(xs) => xs.iter().any(|x| matches(x, t)),
        Predicate::Not(x) => !matches(x, t),
        Predicate::Category(x) => t.category.as_deref() == Some(x),
        Predicate::Currency(x) => t.currency.eq_ignore_ascii_case(x),
    }
}
pub fn validate_program(p: &RuleProgram) -> ValidationReport {
    validate_rules(&p.rules)
}
pub fn classify(
    p: &RuleProgram,
    t: &Transaction,
) -> Result<(Transaction, DecisionExplanation, AuditRecord), String> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| "system clock is before UNIX epoch")?;
    classify_at(p, t, &format!("unix:{}", now.as_secs()))
}

pub fn classify_at(
    p: &RuleProgram,
    t: &Transaction,
    executed_at: &str,
) -> Result<(Transaction, DecisionExplanation, AuditRecord), String> {
    if executed_at.trim().is_empty() {
        return Err("executed_at must be supplied".into());
    }
    let mut out = t.clone();
    let mut matched: Option<&Rule> = None;
    for r in &p.rules {
        if matches(&r.predicate, t) && matched.map(|x| r.priority > x.priority).unwrap_or(true) {
            matched = Some(r)
        }
    }
    let Some(rule) = matched else {
        return Err(format!("no rule matched transaction {}", t.id));
    };
    let mut applied = Vec::new();
    for a in &rule.actions {
        match a {
            Action::SetCategory(c) => {
                out.category = Some(c.clone());
                applied.push(format!("Category changed to {}", c));
            }
            Action::AddFlag(f) => {
                if !out.flags.contains(f) {
                    out.flags.push(f.clone());
                }
                applied.push(format!("Flag added: {}", f));
            }
            Action::Exclude => {
                out.excluded = true;
                applied.push("Transaction excluded".into());
            }
        }
    }
    let final_cat = out
        .category
        .clone()
        .unwrap_or_else(|| "Uncategorized".into());
    let explanation = DecisionExplanation {
        transaction_id: t.id.clone(),
        category: final_cat.clone(),
        reason_rule: rule.id.clone(),
        matched_conditions: vec![format!("predicate {:?} matched", rule.predicate)],
        applied_actions: applied.clone(),
        previous_category: t.category.clone(),
        final_category: final_cat.clone(),
    };
    let input = format!("id={};merchant={};merchant_id={:?};amount={};currency={};date={:?};category={:?};flags={:?};excluded={}", t.id, t.merchant, t.merchant_id, t.amount, t.currency, t.date, t.category, t.flags, t.excluded);
    let output = format!(
        "id={};category={:?};flags={:?};excluded={}",
        out.id, out.category, out.flags, out.excluded
    );
    let audit = AuditRecord::new(
        &p.version,
        &input,
        "finlang-0.2",
        "en-US",
        executed_at,
        &rule.id,
        applied,
        vec![],
        vec![],
        &output,
    );
    Ok((out, explanation, audit))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_and_executes_real_rule() {
        let p=parse_program("version 1.0\nrule groceries priority 10 when merchant contains tesco and amount between 0 100000 then category Groceries and flag Supermarket").unwrap();
        let t = Transaction {
            id: "TX-1".into(),
            merchant: "TESCO Express".into(),
            merchant_id: None,
            amount: 2500,
            currency: "USD".into(),
            date: None,
            category: None,
            flags: vec![],
            excluded: false,
        };
        let (_, e, a) = classify(&p, &t).unwrap();
        assert_eq!(e.final_category, "Groceries");
        assert_eq!(e.reason_rule, "groceries");
        assert!(a.verify_integrity());
    }
    #[test]
    fn rejects_fake_or_incomplete_rules() {
        assert!(parse_program("rule fake 1 2 3").is_err());
    }

    #[test]
    fn parses_quoted_boolean_currency_and_exclude_actions() {
        let p = parse_program("rule r priority 10 when (merchant contains \"Carrefour Market\" or currency EUR) and not category Blocked then category Retail and flag Reviewed and exclude").unwrap();
        let t = Transaction {
            id: "x".into(),
            merchant: "Carrefour Market".into(),
            merchant_id: None,
            amount: 1,
            currency: "USD".into(),
            date: None,
            category: None,
            flags: vec![],
            excluded: false,
        };
        let (out, _, audit) = classify_at(&p, &t, "2027-01-01T00:00:00+00:00").unwrap();
        assert_eq!(out.category.as_deref(), Some("Retail"));
        assert_eq!(out.flags, vec!["Reviewed"]);
        assert!(out.excluded);
        assert!(audit.verify_integrity());
    }
}
