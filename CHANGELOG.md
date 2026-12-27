# Changelog

## 0.3.0-alpha - 2026-12-27

Coq formal verification milestone:

- 71 Rust tests passing (ZK module: Bulletproofs, ConfidentialLedger, ConfidentialTransfer)
- Coq mechanization: 9 files, 600KB .vo
- Determinism PROVED (step_deterministic)
- Progress PROVED (pure fragment)
- Preservation PROVED (arith+compare+if fragment)
- mint_monotonic PROVED
- loan_closed_debt_zero_step: 21/23 step rules PROVED (2 admits: CreateLoan/Repay id ne id0)
- 7 admits documented (Rename ECall args x2, Substitution SF_let, FinancialInvariants x4)

## 0.2.1 - 2026-12-23

Release engineering improvements:

- added crates.io metadata (keywords, categories) for better discoverability
- added rustfmt.toml for consistent formatting
- added `src/confidential.rs` with Bulletproofs range proofs (`commit`, `verify_range`, `verify_opening`)
- added `bulletproofs = "4.0"`, `curve25519-dalek-ng`, and `merlin` dependencies
- clarified description: `zk` provides Schnorr proof-of-knowledge; `confidential` provides real Bulletproofs range proofs
- added `ConfidentialTransfer` (Monero-style: input/output commitments, range proofs, Schnorr balance proof) with `create_transfer` / `verify_transfer`
- added `BalanceProof` Schnorr proof over the blinding generator (`B_blinding`) for hidden-amount balance verification

## 0.2.0 - 2026-12-20

Release preparation for the integrated financial rule engine and production-oriented review:

- integrated checked `Money` values across parser, type checker, interpreter, bytecode, and VM
- added quoted rule grammar with parentheses and `AND`/`OR`/`NOT`
- implemented category, flags, exclusion, currency, audit, and deterministic rule execution
- added canonical audit records and reproducible execution evidence
- replaced governance HMAC approval signatures with Ed25519 signatures and public-key verification
- separated approval roles from signing credentials
- added typed date validity and content-hash rule-pack comparison
- made pattern distribution analysis independent of input order
- expanded conformance checks to values, state, errors, and VM trace roots
- added multi-platform CI, package validation, and release metadata

This release still requires independent security review before use as production financial infrastructure.

## 0.1.3 - 2026-08-30

Updated the FinLang prototype with the current deterministic financial-language implementation, including:

- complete text lexer/parser coverage
- compiler diagnostics and typed compilation
- financial execution semantics
- atomic runtime execution
- deterministic bytecode
- bytecode stack verification
- verified VM execution
- execution traces and trace roots
- deterministic state and program commitments
- oracle inputs and policy-based oracle validation
- linear resource tracking for loans and assets
- checked financial arithmetic
- rollback on failed VM execution
- cryptographic execution-statement verification
- negative and regression tests
- property-based testing
- fuzzing infrastructure
- formal semantics documentation and proof artifacts
- threat-model and security documentation
- FinLang CLI commands and examples
- release and package metadata

## 0.1.0 - 2026-08-30

Added complete text lexer/parser coverage for financial operations, compiler diagnostics, typed compilation, atomic runtime execution, deterministic bytecode, stack verification, VM execution, execution traces, state/program commitments, negative tests, arithmetic checks, formal semantics documentation, threat modeling, CLI commands, examples, and production metadata.
