//! Confidential amounts via Bulletproofs range proofs.
//!
//! Hides a u64 value behind a Pedersen commitment and proves in
//! zero knowledge that the committed value lies in [0, 2^bits).

use bulletproofs::{BulletproofGens, PedersenGens, RangeProof};
use curve25519_dalek_ng::ristretto::CompressedRistretto;
use curve25519_dalek_ng::scalar::Scalar;
use merlin::Transcript;
use rand_core::OsRng;

/// Default range size: covers full u64 amounts.
pub const RANGE_BITS: usize = 64;

const TRANSCRIPT_LABEL: &[u8] = b"finlang/confidential/range/1";

/// A Pedersen commitment + Bulletproof range proof for a hidden u64.
#[derive(Debug, Clone)]
pub struct ConfidentialAmount {
    pub commitment: CompressedRistretto,
    pub proof: RangeProof,
    pub bits: usize,
}

/// Witness: the actual amount and the blinding factor.
/// MUST be kept secret - revealing it breaks confidentiality.
#[derive(Debug, Clone)]
pub struct Opening {
    pub amount: u64,
    pub blinding: Scalar,
}

/// Commit to amount with fresh randomness and produce a range proof that
/// 0 <= amount < 2^bits.
pub fn commit(amount: u64, bits: usize) -> Result<(ConfidentialAmount, Opening), String> {
    let pc_gens = PedersenGens::default();
    let bp_gens = BulletproofGens::new(bits, 1);
    let blinding = Scalar::random(&mut OsRng);

    let mut transcript = Transcript::new(TRANSCRIPT_LABEL);
    let (proof, commitment) =
        RangeProof::prove_single(&bp_gens, &pc_gens, &mut transcript, amount, &blinding, bits)
            .map_err(|e| format!("range proof generation failed: {e:?}"))?;

    let ca = ConfidentialAmount {
        commitment,
        proof,
        bits,
    };
    let opening = Opening { amount, blinding };
    Ok((ca, opening))
}

/// Verify that the range proof is valid for the commitment.
/// Does NOT require the opening.
pub fn verify_range(ca: &ConfidentialAmount) -> bool {
    let pc_gens = PedersenGens::default();
    let bp_gens = BulletproofGens::new(ca.bits, 1);
    let mut transcript = Transcript::new(TRANSCRIPT_LABEL);

    ca.proof
        .verify_single(&bp_gens, &pc_gens, &mut transcript, &ca.commitment, ca.bits)
        .is_ok()
}

/// Verify that an opening (amount, blinding) matches the commitment.
pub fn verify_opening(ca: &ConfidentialAmount, opening: &Opening) -> bool {
    let pc_gens = PedersenGens::default();
    let expected = pc_gens
        .commit(Scalar::from(opening.amount), opening.blinding)
        .compress();
    expected == ca.commitment
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commit_and_verify_valid_range() {
        let (ca, opening) = commit(1000, RANGE_BITS).expect("commit failed");
        assert!(verify_range(&ca), "range proof should verify");
        assert!(verify_opening(&ca, &opening), "opening should match");
    }

    #[test]
    fn zero_amount_verifies() {
        let (ca, opening) = commit(0, RANGE_BITS).expect("commit failed");
        assert!(verify_range(&ca));
        assert!(verify_opening(&ca, &opening));
    }

    #[test]
    fn max_u64_amount_verifies() {
        let (ca, opening) = commit(u64::MAX, RANGE_BITS).expect("commit failed");
        assert!(verify_range(&ca));
        assert!(verify_opening(&ca, &opening));
    }

    #[test]
    fn wrong_opening_rejected() {
        let (ca, _) = commit(1000, RANGE_BITS).expect("commit failed");
        let fake = Opening {
            amount: 999,
            blinding: Scalar::random(&mut OsRng),
        };
        assert!(!verify_opening(&ca, &fake));
    }

    #[test]
    fn swapped_commitment_fails_range_verify() {
        let (ca_a, _) = commit(1000, RANGE_BITS).expect("commit failed");
        let (ca_b, _) = commit(500, RANGE_BITS).expect("commit failed");
        let mixed = ConfidentialAmount {
            commitment: ca_b.commitment,
            proof: ca_a.proof,
            bits: ca_a.bits,
        };
        assert!(!verify_range(&mixed));
    }
}

// ============================================================================
// ConfidentialLedger - stores committed balances with range proofs
// ============================================================================

use std::collections::HashMap;

/// A ledger that stores committed (hidden) balances with range proofs.
///
/// Openings (amount + blinding factor) are NOT stored - callers must keep
/// them secret. The ledger only sees commitments and proofs.
#[derive(Debug, Default)]
pub struct ConfidentialLedger {
    accounts: HashMap<String, ConfidentialAmount>,
}

impl ConfidentialLedger {
    pub fn new() -> Self {
        Self {
            accounts: HashMap::new(),
        }
    }

    /// Deposit an amount into a new account.
    /// Returns the opening - caller MUST store it securely to later prove
    /// ownership of the committed amount.
    /// Fails if the account already exists.
    pub fn deposit(&mut self, account: &str, amount: u64) -> Result<Opening, String> {
        if self.accounts.contains_key(account) {
            return Err(format!("account '{}' already exists", account));
        }
        let (ca, opening) = commit(amount, RANGE_BITS)?;
        self.accounts.insert(account.to_string(), ca);
        Ok(opening)
    }

    /// Verify the range proof of a single account.
    pub fn verify_account(&self, account: &str) -> bool {
        self.accounts
            .get(account)
            .map(verify_range)
            .unwrap_or(false)
    }

    /// Verify all range proofs in the ledger.
    pub fn verify_all(&self) -> bool {
        self.accounts.values().all(verify_range)
    }

    /// Verify that an opening matches the stored commitment for account.
    pub fn verify_opening(&self, account: &str, opening: &Opening) -> bool {
        self.accounts
            .get(account)
            .map(|ca| verify_opening(ca, opening))
            .unwrap_or(false)
    }

    pub fn contains(&self, account: &str) -> bool {
        self.accounts.contains_key(account)
    }

    pub fn account_count(&self) -> usize {
        self.accounts.len()
    }
}

#[cfg(test)]
mod ledger_tests {
    use super::*;

    #[test]
    fn deposit_creates_verifiable_commitment() {
        let mut ledger = ConfidentialLedger::new();
        let opening = ledger.deposit("alice", 1000).expect("deposit failed");
        assert!(ledger.verify_account("alice"));
        assert!(ledger.verify_opening("alice", &opening));
    }

    #[test]
    fn duplicate_account_rejected() {
        let mut ledger = ConfidentialLedger::new();
        ledger.deposit("alice", 1000).expect("first deposit");
        let result = ledger.deposit("alice", 500);
        assert!(result.is_err());
        assert_eq!(ledger.account_count(), 1);
    }

    #[test]
    fn nonexistent_account_rejected() {
        let ledger = ConfidentialLedger::new();
        assert!(!ledger.verify_account("bob"));
        assert!(!ledger.contains("bob"));
    }

    #[test]
    fn verify_all_with_multiple_accounts() {
        let mut ledger = ConfidentialLedger::new();
        ledger.deposit("alice", 1000).unwrap();
        ledger.deposit("bob", 250).unwrap();
        ledger.deposit("carol", 0).unwrap();
        assert_eq!(ledger.account_count(), 3);
        assert!(ledger.verify_all());
    }

    #[test]
    fn wrong_opening_for_account_rejected() {
        let mut ledger = ConfidentialLedger::new();
        let alice_opening = ledger.deposit("alice", 1000).unwrap();
        ledger.deposit("bob", 500).unwrap();
        // Alice's opening should not verify against Bob's account
        assert!(!ledger.verify_opening("bob", &alice_opening));
    }
}

// ============================================================================
// ConfidentialTransfer - Monero-style confidential transfer primitive
// ============================================================================

use curve25519_dalek_ng::ristretto::RistrettoPoint;
use sha2::{Digest, Sha512};

/// Schnorr proof of knowledge of the excess blinding factor between
/// input and output commitments.
#[derive(Debug, Clone)]
pub struct BalanceProof {
    pub nonce_commitment: CompressedRistretto,
    pub response: Scalar,
}

fn balance_challenge(
    excess_commitment: &CompressedRistretto,
    nonce_commitment: &CompressedRistretto,
) -> Scalar {
    let mut h = Sha512::new();
    h.update(b"FinLang/Confidential/Balance/1");
    h.update(excess_commitment.as_bytes());
    h.update(nonce_commitment.as_bytes());
    let hash = h.finalize();
    let mut wide = [0u8; 64];
    wide.copy_from_slice(&hash);
    Scalar::from_bytes_mod_order_wide(&wide)
}

fn prove_balance(
    excess_scalar: &Scalar,
    excess_commitment: &CompressedRistretto,
    b_blinding: &RistrettoPoint,
) -> BalanceProof {
    let nonce = Scalar::random(&mut OsRng);
    let nonce_point = (b_blinding * nonce).compress();
    let c = balance_challenge(excess_commitment, &nonce_point);
    BalanceProof {
        nonce_commitment: nonce_point,
        response: nonce + c * excess_scalar,
    }
}

fn verify_balance(
    proof: &BalanceProof,
    excess_commitment: &CompressedRistretto,
    b_blinding: &RistrettoPoint,
) -> bool {
    let Some(nonce_point) = proof.nonce_commitment.decompress() else {
        return false;
    };
    let Some(excess_point) = excess_commitment.decompress() else {
        return false;
    };
    let c = balance_challenge(excess_commitment, &proof.nonce_commitment);
    (b_blinding * proof.response) == (nonce_point + excess_point * c)
}

/// A confidential transfer: moves the same (hidden) amount from one commitment
/// to another with a fresh blinding factor.
#[derive(Debug, Clone)]
pub struct ConfidentialTransfer {
    pub input_commitment: CompressedRistretto,
    pub input_range_proof: RangeProof,
    pub output_commitment: CompressedRistretto,
    pub output_range_proof: RangeProof,
    pub balance_proof: BalanceProof,
    pub bits: usize,
}

/// Create a confidential transfer from input_opening to a fresh output blinding.
pub fn create_transfer(
    input_opening: &Opening,
    output_blinding: Scalar,
    bits: usize,
) -> Result<(ConfidentialTransfer, Opening), String> {
    let pc_gens = PedersenGens::default();
    let bp_gens = BulletproofGens::new(bits, 1);

    let amount_scalar = Scalar::from(input_opening.amount);
    let input_commitment = pc_gens
        .commit(amount_scalar, input_opening.blinding)
        .compress();
    let output_commitment = pc_gens.commit(amount_scalar, output_blinding).compress();

    let mut transcript = Transcript::new(TRANSCRIPT_LABEL);
    let (input_proof, _) = RangeProof::prove_single(
        &bp_gens,
        &pc_gens,
        &mut transcript,
        input_opening.amount,
        &input_opening.blinding,
        bits,
    )
    .map_err(|e| format!("input range proof failed: {e:?}"))?;

    let mut transcript = Transcript::new(TRANSCRIPT_LABEL);
    let (output_proof, _) = RangeProof::prove_single(
        &bp_gens,
        &pc_gens,
        &mut transcript,
        input_opening.amount,
        &output_blinding,
        bits,
    )
    .map_err(|e| format!("output range proof failed: {e:?}"))?;

    let excess_scalar = input_opening.blinding - output_blinding;
    let b_blinding = pc_gens.B_blinding;
    let excess_commitment = (b_blinding * excess_scalar).compress();
    let balance_proof = prove_balance(&excess_scalar, &excess_commitment, &b_blinding);

    Ok((
        ConfidentialTransfer {
            input_commitment,
            input_range_proof: input_proof,
            output_commitment,
            output_range_proof: output_proof,
            balance_proof,
            bits,
        },
        Opening {
            amount: input_opening.amount,
            blinding: output_blinding,
        },
    ))
}

/// Verify a confidential transfer.
pub fn verify_transfer(transfer: &ConfidentialTransfer) -> bool {
    let pc_gens = PedersenGens::default();
    let bp_gens = BulletproofGens::new(transfer.bits, 1);

    let mut transcript = Transcript::new(TRANSCRIPT_LABEL);
    if transfer
        .input_range_proof
        .verify_single(
            &bp_gens,
            &pc_gens,
            &mut transcript,
            &transfer.input_commitment,
            transfer.bits,
        )
        .is_err()
    {
        return false;
    }

    let mut transcript = Transcript::new(TRANSCRIPT_LABEL);
    if transfer
        .output_range_proof
        .verify_single(
            &bp_gens,
            &pc_gens,
            &mut transcript,
            &transfer.output_commitment,
            transfer.bits,
        )
        .is_err()
    {
        return false;
    }

    let Some(c_in) = transfer.input_commitment.decompress() else {
        return false;
    };
    let Some(c_out) = transfer.output_commitment.decompress() else {
        return false;
    };
    let excess_commitment = (c_in - c_out).compress();

    let b_blinding = pc_gens.B_blinding;
    verify_balance(&transfer.balance_proof, &excess_commitment, &b_blinding)
}

#[cfg(test)]
mod transfer_tests {
    use super::*;

    #[test]
    fn valid_transfer_verifies() {
        let (_, opening) = commit(1000, RANGE_BITS).unwrap();
        let out_blinding = Scalar::random(&mut OsRng);
        let (transfer, new_opening) = create_transfer(&opening, out_blinding, RANGE_BITS).unwrap();
        assert!(verify_transfer(&transfer));
        assert_eq!(new_opening.amount, 1000);
    }

    #[test]
    fn zero_transfer_verifies() {
        let (_, opening) = commit(0, RANGE_BITS).unwrap();
        let out_blinding = Scalar::random(&mut OsRng);
        let (transfer, _) = create_transfer(&opening, out_blinding, RANGE_BITS).unwrap();
        assert!(verify_transfer(&transfer));
    }

    #[test]
    fn max_u64_transfer_verifies() {
        let (_, opening) = commit(u64::MAX, RANGE_BITS).unwrap();
        let out_blinding = Scalar::random(&mut OsRng);
        let (transfer, _) = create_transfer(&opening, out_blinding, RANGE_BITS).unwrap();
        assert!(verify_transfer(&transfer));
    }

    #[test]
    fn tampered_balance_response_rejected() {
        let (_, opening) = commit(1000, RANGE_BITS).unwrap();
        let out_blinding = Scalar::random(&mut OsRng);
        let (mut transfer, _) = create_transfer(&opening, out_blinding, RANGE_BITS).unwrap();
        transfer.balance_proof.response += Scalar::from(1u64);
        assert!(!verify_transfer(&transfer));
    }

    #[test]
    fn swapped_commitments_rejected() {
        let (_, opening) = commit(1000, RANGE_BITS).unwrap();
        let out_blinding = Scalar::random(&mut OsRng);
        let (mut transfer, _) = create_transfer(&opening, out_blinding, RANGE_BITS).unwrap();
        std::mem::swap(
            &mut transfer.input_commitment,
            &mut transfer.output_commitment,
        );
        assert!(!verify_transfer(&transfer));
    }

    #[test]
    fn tampered_output_commitment_rejected() {
        let (_, opening) = commit(1000, RANGE_BITS).unwrap();
        let out_blinding = Scalar::random(&mut OsRng);
        let (mut transfer, _) = create_transfer(&opening, out_blinding, RANGE_BITS).unwrap();
        let (other_ca, _) = commit(500, RANGE_BITS).unwrap();
        transfer.output_commitment = other_ca.commitment;
        assert!(!verify_transfer(&transfer));
    }
}
