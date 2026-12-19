# FinLang 0.2.0 Release Procedure

## Preconditions

Run the complete local gate before tagging:

```bash
cargo fmt --all -- --check
cargo check --workspace --all-targets --all-features
cargo test --workspace --all-features
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo package -p finlang-core --locked
```

The GitHub Actions workflow runs the same checks on Linux, macOS, and Windows. The package job validates `finlang-core` and checks the CLI build. The CLI package depends on the published `finlang-core` version, so its crates.io package check must occur after the core release exists in the registry.

## GitHub

Update the version in both package manifests and `Cargo.lock`, review `CHANGELOG.md`, then create the release commit and tag:

```bash
git diff --check
git status
git add Cargo.toml Cargo.lock crates/finlang-cli/Cargo.toml src .github README.md CHANGELOG.md IMPLEMENTATION.md RELEASE.md examples
git commit -m "Release FinLang 0.2.0"
git tag -a v0.2.0 -m "FinLang 0.2.0"
git push origin master --follow-tags
```

Do not push until the final diff and the CI workflow have been reviewed by the maintainers.

## crates.io

Authenticate with a crates.io token in the publishing environment. Publish the library first, then the CLI:

```bash
cargo login
cargo publish -p finlang-core --locked
# Wait for finlang-core 0.2.0 to be indexed, then:
cargo publish -p finlang --locked
```

The CLI depends on `finlang-core = 0.2.0`, so publishing the CLI before the core is indexed will fail by design. Never put a crates.io token in the repository or GitHub workflow logs.

## Security release note

Rule-pack approval uses Ed25519 signatures. The signing seed must stay outside the repository and deployment logs. Distribute only the public verification key to verifiers. The implementation verifies the signature, signer public key, content hash, and canonical signing payload.

This release is not a claim of production financial safety. An independent security audit, threat-model review, dependency review, and operational key-management review remain required before production financial deployment.

## Python/PyPI

This repository produces Rust crates and a Rust CLI. It does not contain Python bindings and must not be uploaded to PyPI as if it were a Python package. A future PyPI release requires a separate PyO3/maturin package, Python API contract, wheels, and Python test matrix.
