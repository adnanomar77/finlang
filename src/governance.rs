use crate::financial::Date;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PackStatus {
    Draft,
    Approved,
    Rejected,
    Retired,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApprovalRole {
    Owner,
    Compliance,
    Auditor,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApprovalAuthority {
    pub principal: String,
    pub role: ApprovalRole,
}
impl ApprovalAuthority {
    pub fn new(principal: impl Into<String>, role: ApprovalRole) -> Result<Self, String> {
        let principal = principal.into();
        if principal.trim().is_empty() {
            return Err("approval authority requires principal".into());
        }
        Ok(Self { principal, role })
    }
    pub fn can_approve(&self) -> bool {
        matches!(self.role, ApprovalRole::Owner | ApprovalRole::Compliance)
    }
}

#[derive(Clone)]
pub struct ApprovalCredential {
    signing_key: SigningKey,
}
impl std::fmt::Debug for ApprovalCredential {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ApprovalCredential")
            .field(
                "public_key",
                &hex(self.signing_key.verifying_key().as_bytes()),
            )
            .finish()
    }
}
impl ApprovalCredential {
    pub fn from_seed(seed: [u8; 32]) -> Self {
        Self {
            signing_key: SigningKey::from_bytes(&seed),
        }
    }
    pub fn verifying_key(&self) -> VerifyingKey {
        self.signing_key.verifying_key()
    }
    fn sign(&self, payload: &[u8]) -> Signature {
        self.signing_key.sign(payload)
    }
}
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}
fn sha256(s: &str) -> String {
    hex(&Sha256::digest(s.as_bytes()))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RulePack {
    pub name: String,
    pub version: String,
    pub status: PackStatus,
    pub effective_from: String,
    pub effective_until: Option<String>,
    pub owner: String,
    pub change_log: Vec<String>,
    pub signature: Option<String>,
    pub signer_public_key: Option<String>,
    pub rule_content: String,
    pub content_hash: String,
}
impl RulePack {
    pub fn new(
        name: impl Into<String>,
        version: impl Into<String>,
        owner: impl Into<String>,
        effective_from: &str,
        effective_until: Option<&str>,
        rule_content: impl Into<String>,
    ) -> Result<Self, String> {
        Date::parse(effective_from)?;
        if let Some(end) = effective_until {
            Date::parse(end)?;
            if end <= effective_from {
                return Err("effective_until must be after effective_from".into());
            }
        }
        let rule_content = rule_content.into();
        let content_hash = sha256(&rule_content);
        Ok(Self {
            name: name.into(),
            version: version.into(),
            status: PackStatus::Draft,
            effective_from: effective_from.into(),
            effective_until: effective_until.map(str::to_string),
            owner: owner.into(),
            change_log: vec![],
            signature: None,
            signer_public_key: None,
            rule_content,
            content_hash,
        })
    }
    pub fn approve(
        &mut self,
        authority: &ApprovalAuthority,
        credential: &ApprovalCredential,
    ) -> Result<(), String> {
        if self.owner.is_empty() {
            return Err("rule pack owner is required".into());
        }
        if !authority.can_approve() {
            return Err("authority role is not allowed to approve rule packs".into());
        }
        if self.content_hash != sha256(&self.rule_content) {
            return Err("rule content hash mismatch".into());
        }
        let signature = credential.sign(self.signing_payload().as_bytes());
        self.signature = Some(hex(&signature.to_bytes()));
        self.signer_public_key = Some(hex(credential.verifying_key().as_bytes()));
        self.status = PackStatus::Approved;
        self.change_log
            .push(format!("approved by {}", authority.principal));
        Ok(())
    }
    pub fn is_effective(&self, date: &str) -> bool {
        let Ok(d) = Date::parse(date) else {
            return false;
        };
        let Ok(from) = Date::parse(&self.effective_from) else {
            return false;
        };
        self.status == PackStatus::Approved
            && date_key(&d) >= date_key(&from)
            && self
                .effective_until
                .as_ref()
                .map(|x| {
                    Date::parse(x)
                        .map(|u| date_key(&d) < date_key(&u))
                        .unwrap_or(false)
                })
                .unwrap_or(true)
    }
    pub fn verify_signature(&self, verifying_key: &VerifyingKey) -> bool {
        let (Some(sig_hex), Some(pk_hex)) = (&self.signature, &self.signer_public_key) else {
            return false;
        };
        if pk_hex.as_str() != hex(verifying_key.as_bytes())
            || self.content_hash != sha256(&self.rule_content)
        {
            return false;
        }
        let Ok(bytes) = decode_hex(sig_hex) else {
            return false;
        };
        if bytes.len() != 64 {
            return false;
        }
        let mut raw = [0u8; 64];
        raw.copy_from_slice(&bytes);
        verifying_key
            .verify(
                self.signing_payload().as_bytes(),
                &Signature::from_bytes(&raw),
            )
            .is_ok()
    }
    fn signing_payload(&self) -> String {
        format!(
            "{}|{}|{}|{}|{}|{}",
            self.name,
            self.version,
            self.owner,
            self.effective_from,
            self.effective_until.as_deref().unwrap_or(""),
            self.content_hash
        )
    }
    pub fn sign(&mut self, _signature: String) -> Result<(), String> {
        Err("use approve(authority, credential) to create an Ed25519 signature".into())
    }
}
fn decode_hex(s: &str) -> Result<Vec<u8>, String> {
    if !s.len().is_multiple_of(2) {
        return Err("odd hex length".into());
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|_| "invalid hex".into()))
        .collect()
}
fn date_key(d: &Date) -> (u16, u8, u8) {
    (d.year, d.month, d.day)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleChange {
    pub rule_id: String,
    pub before: String,
    pub after: String,
}
pub fn compare(a: &RulePack, b: &RulePack) -> Vec<RuleChange> {
    if a.content_hash == b.content_hash {
        vec![]
    } else {
        vec![RuleChange {
            rule_id: b.name.clone(),
            before: a.rule_content.clone(),
            after: b.rule_content.clone(),
        }]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn approval_requires_role_and_verifies_ed25519_signature() {
        let mut p = RulePack::new(
            "Retail",
            "2.4.0",
            "Compliance",
            "2027-01-01",
            None,
            "rule a",
        )
        .unwrap();
        let auditor = ApprovalAuthority::new("audit", ApprovalRole::Auditor).unwrap();
        let credential = ApprovalCredential::from_seed([7; 32]);
        assert!(p.approve(&auditor, &credential).is_err());
        let authority = ApprovalAuthority::new("reviewer", ApprovalRole::Compliance).unwrap();
        p.approve(&authority, &credential).unwrap();
        assert!(p.verify_signature(&credential.verifying_key()));
        assert!(p.is_effective("2027-01-02"));
    }
    #[test]
    fn tampering_or_wrong_key_fails() {
        let mut p = RulePack::new("R", "1", "o", "2027-01-01", None, "rule a").unwrap();
        let a = ApprovalAuthority::new("reviewer", ApprovalRole::Owner).unwrap();
        let c = ApprovalCredential::from_seed([1; 32]);
        p.approve(&a, &c).unwrap();
        let other = ApprovalCredential::from_seed([2; 32]);
        assert!(!p.verify_signature(&other.verifying_key()));
        p.rule_content = "rule changed".into();
        assert!(!p.verify_signature(&c.verifying_key()));
    }
    #[test]
    fn comparison_uses_rule_content_not_change_log() {
        let a = RulePack::new("R", "1", "o", "2027-01-01", None, "rule a").unwrap();
        let b = RulePack::new("R", "2", "o", "2027-01-01", None, "rule b").unwrap();
        assert_eq!(compare(&a, &b).len(), 1);
    }
}
