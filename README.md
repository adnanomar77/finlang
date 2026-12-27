FinLang

FinLang is a deterministic, statically checked financial-contract language prototype designed for expressing financial state transitions with explicit resource, oracle, policy, and execution semantics.

The implementation provides a complete compilation and execution pipeline:

source .fin â†’ lexer â†’ parser â†’ AST â†’ type checker â†’ typed AST â†’ bytecode â†’ verified VM â†’ atomic state transition

The current semantics version is finlang-0.2.

Language

FinLang provides:

* statically checked financial expressions
* arithmetic and comparison operators
* conditional expressions
* lexical bindings with let ... in ...
* typed function definitions and calls
* financial state transitions
* explicit oracle inputs
* policy-based oracle validation
* verified oracle values
* explicit unsafe trust boundaries
* linear loans and financial assets
* deterministic execution semantics

Grammar

The expression grammar includes:

expr ::= let IDENT = expr in expr
       | if expr then expr else expr
       | fn(PARAMS) -> TYPE { expr }
       | expr ( expr-list )
       | mint(IDENT, expr)
       | transfer(IDENT, IDENT, expr)
       | oracleRead(feedA|feedB)
       | validate(expr, PriceBounds)
       | toAmount(expr)
       | unsafeAssumeTrusted(expr)
       | createLoan(IDENT, IDENT, IDENT, expr, IDENT, expr, NUMBER)
       | repay(IDENT, IDENT, expr, expr)
       | priceUpdate(expr, expr)
       | liquidate(expr)
       | money(NUMBER, CURRENCY, SCALE)
       | NUMBER
       | IDENT

Comments begin with //.

Decimal literals such as 1.5 are supported for ratio-related operations.

Financial Operations

FinLang currently implements:

mint(...)
transfer(...)
createLoan(...)
repay(...)
priceUpdate(...)
liquidate(...)

The runtime enforces financial invariants including ownership, balances, collateral ratios, loan status, repayment limits, liquidation conditions, and checked arithmetic.

Oracle and Policy System

Oracle inputs are explicit execution inputs:

oracleRead(feedA)
oracleRead(feedB)

Oracle values can be validated through executable policies:

policy Minimum(x: Amount) {
    x >= 100
} in validate(oracleRead(feedA), Minimum)

The verified-oracle flow is:

Oracle
  â†“
validate(...)
  â†“
Verified
  â†“
toAmount(...)
  â†“
Amount

An explicit unsafe boundary is also available:

unsafeAssumeTrusted(oracleRead(feedA))

This operation bypasses normal verified-oracle conversion and is therefore represented as a distinct trust boundary.

Linear Resources

FinLang uses linear resource tracking for resources such as loans and financial assets.

A consumed linear resource cannot be consumed again.

The type system therefore rejects repeated use of resources such as an already-consumed loan and rejects programs that leave required linear resources unused.

Deterministic Virtual Machine

FinLang compiles typed programs into a deterministic bytecode representation executed by a verified VM.

The VM includes:

* bytecode version checking
* stack verification
* deterministic instruction execution
* execution tracing
* deterministic state digests
* program and bytecode commitments
* atomic state transitions
* rollback on failed execution

Given the same source program, bytecode, initial state, and oracle input sequence, execution is designed to produce the same result, final state, and trace root.

Execution Statements and Verification

The runtime produces execution evidence containing deterministic commitments over execution-related data.

The repository also contains cryptographic verification functionality for execution statements, including regression tests demonstrating that valid statements verify while modified statements or responses fail verification.

These mechanisms are part of the prototype and should not be interpreted as a production cryptographic system without independent security review.

Safety Properties

The current implementation includes:

* static type checking
* linear resource checking
* oracle/policy separation
* checked arithmetic
* financial invariant enforcement
* bytecode verification
* atomic commit/rollback semantics
* deterministic state hashing
* deterministic oracle queues
* execution trace commitments
* negative tests for invalid programs and invalid execution states

Verification and Testing

Run the complete Rust test suite:

cargo test --workspace

Check formatting:

cargo fmt --all -- --check

Run Clippy with warnings treated as errors:

cargo clippy --workspace --all-targets --all-features -- -D warnings

The repository also contains:

* property-based tests
* lexer robustness tests
* fuzzing infrastructure
* formal semantics documentation
* Coq proof artifacts
* security and threat-model documentation

The governance module uses Ed25519 signatures for rule-pack approvals. Approval roles are kept separate from signing credentials, and signatures are verified with an explicit public key.

CLI

After installation:

cargo install finlang

Check a program:

finlang check examples/loan.fin

Compile a program:

finlang compile examples/loan.fin

Run a program:

finlang run examples/loan.fin

Format a program:

finlang format examples/loan.fin

Run the programâ€™s test workflow:

finlang test

The CLI also supports explicit oracle inputs:

finlang run program.fin --feedA 750

and named oracle inputs:

finlang run program.fin --oracle price 750

A live oracle demonstration is available through:

finlang run program.fin --live

Examples

The repository includes:

examples/arithmetic.fin
examples/loan.fin

The examples demonstrate deterministic arithmetic, conditional execution, financial state transitions, and verified oracle usage.

Project Structure

src/
â”œâ”€â”€ ast.rs
â”œâ”€â”€ lexer.rs
â”œâ”€â”€ parser.rs
â”œâ”€â”€ type_checker.rs
â”œâ”€â”€ typed_ast.rs
â”œâ”€â”€ compiler.rs
â”œâ”€â”€ bytecode.rs
â”œâ”€â”€ interpreter.rs
â”œâ”€â”€ state.rs
â”œâ”€â”€ effects.rs
â”œâ”€â”€ abstract_interpreter.rs
â””â”€â”€ zk.rs
tests/
â”œâ”€â”€ full_program_tests.rs
â”œâ”€â”€ functions.rs
â”œâ”€â”€ language_features.rs
â”œâ”€â”€ policies.rs
â”œâ”€â”€ property_tests.rs
â”œâ”€â”€ roadmap_tests.rs
â””â”€â”€ vm_tests.rs
fuzz/
proofs/
docs/

Documentation

* Language Reference â€” Complete language specification.
* Getting Started â€” Installation and first-use guide.
* Formal Semantics â€” Execution model and safety obligations.
* Threat Model â€” Security assumptions and threat considerations.
* Security â€” Security reporting information.
* Security Audit â€” Internal security review scope.

Release status

FinLang 0.2.0 is prepared for GitHub and crates.io release validation.

The implementation is designed to provide a deterministic and statically checked foundation for financial-contract execution, including a typed language, linear resources, oracle policies, bytecode execution, atomic state transitions, execution evidence, and verification mechanisms.

It is not presented as production financial infrastructure until an independent security audit is completed. PyPI publication is not applicable to the Rust crates; Python bindings would require a separate PyO3/maturin package.

## Confidential amounts (Bulletproofs)

`finlang-core` exposes a `confidential` module for hiding amounts
behind Pedersen commitments and proving in zero knowledge that the
committed value lies in `[0, 2^64)`.

- `commit(amount, bits) -> (ConfidentialAmount, Opening)`
- `verify_range(&ConfidentialAmount) -> bool`
- `verify_opening(&ConfidentialAmount, &Opening) -> bool`
- `ConfidentialLedger` - stores only commitments (no openings)
- `ConfidentialTransfer` - Monero-style hidden transfer with
  input/output range proofs and a Schnorr balance proof
  (`create_transfer` / `verify_transfer`)

Dependencies added: `bulletproofs = "4.0"`, `curve25519-dalek-ng = "4.1"`, `merlin = "3"`.

## Formal verification status (v0.3.0-alpha)

Coq mechanization (coq/FinLang/, Rocq 9.1):
- **Syntax.v** â€” AST + state (nat variables + fresh + all_vars)
- **Typing.v** â€” 28 typing rules (T_Let freshness)
- **Semantics.v** â€” 23 step rules (arithmetic, comparisons, If, Let, Call, Mint, Transfer, CreateLoan, Repay)
- **Determinism.v** â€” **proved** (step_deterministic, no admits)
- **Progress.v** â€” **proved** (progress_pure, pure fragment)
- **Preservation.v** â€” **proved** (preservation_arith, arith+compare+if fragment)
- **Rename.v** â€” rename_noop + rename_avoids (2 admits: ECall args)
- **FinancialInvariants.v** â€” mint_monotonic (proved); loan_closed_debt_zero_step (21/23 rules; 2 admits: CreateLoan/Repay idâ‰ id0); loan_closed_debt_zero_reachable (admitted); active_safe_not_liquidatable (admitted); transfer_conservation (admitted)
- **Substitution.v** â€” subst_preserves_subst_frag (admitted: SF_let alpha-conversion)

**Total**: 7 admits tracked (2 Rename ECall args + 1 Substitution alpha-conversion + 4 FinancialInvariants).
