# Rust validation

## Policy 1.2.7 — local source integration, 12-07-2026

Base: `36d7903e03a10add403b4073ccf9448f9ce46cc7`. The candidate adds EXEC-014 and S34, regenerates the guide and integrity files, and refreshes the reading manifest. Validation used the repository-pinned Rust/Cargo **1.99.1** in the installed Ubuntu WSL2 environment on its native Linux filesystem.

`cargo run --locked -- build`, `cargo run --locked -- refresh-manifest`, `cargo fmt --all -- --check`, strict workspace Clippy, `cargo test --workspace --locked`, `cargo run --locked -- check`, and `git diff --check` passed. The workspace test run reported **191 passed, 0 failed, 6 ignored**; the ignored tests are annotated as pinned historical Python parity tests for dedicated CI. The structural check reported **164 standing rules and 46 verification rules**.

An initial generator attempt on the Windows-mounted worktree stopped at its output-identity guard. Its retained recovery copy had the same SHA-256 and length as the unchanged tracked adapter; it was removed after that comparison. No generated tracked file changed in that attempt. The build and validation then passed in the native WSL checkout. Native Windows compilation and exact-head required Ubuntu/Windows PR checks remain pending. S34's fresh, resumed, cross-agent, duplicate/correction, privacy-projection, no-native-title, and silent-automation behavior cases have not yet been exercised in live runtimes; Issue #34 remains open. These local checks do not prove model/runtime adoption.

## Audit receipt working-tree guard

Audit receipt creation and validation require Git 2.36.0 or newer. Older versions can interpret core.fsmonitor=false as a hook path rather than the boolean setting.

Before `git status` or hashing, the guard checks tracked paths against both working-tree and cached filter attributes and rejects any path whose `filter` attribute is set. This prevents status or hashing from invoking configured clean-filter commands. For other tracked stage-zero regular files, it compares the `git hash-object --path` digest with the index object ID, in addition to Git status checks. Symlinks, submodules, and unmerged index entries fail closed. `hash-object` does not write objects unless `-w` is supplied.

See [Git configuration](https://git-scm.com/docs/git-config#Documentation/git-config.txt-corefsmonitor), [git check-attr](https://git-scm.com/docs/git-check-attr), and [git hash-object](https://git-scm.com/docs/git-hash-object).

## Policy 1.2.3 — local evidence, 10-16-2026

Base: `4f519c3ea1ed120d36aefea014fbf31bc0593304`; review branch `audit/preserve-verification-history`. Linux x86_64, Rust 1.99.1, Cargo edition 2024. The official release notes retrieved on this date also identify 1.99.1 as stable; no compiler or dependency update was made. Consulted the official Rust Book's testing guidance and relevant standard-library/Cargo/Clippy/rustfmt/edition documentation for the focused validator change; no exhaustive Reference read or performance claim is made.

The new removal regression failed before the repair with `silently deleted AUTH-01`. After repair, `cargo test --workspace --locked` passed **87 tests**: 12 independent-auditor, 24 adoption, 26 security, and 25 validation tests, with no failures or ignored cases. `cargo fmt --all -- --check` and strict workspace Clippy also passed. After regeneration and manifest refresh, `cargo run --locked -- check` and `cargo run --locked -p guidebook-audit -- check .` passed with 159 standing and 46 verification rules. Remote CI evidence for the delivered commit belongs in its PR; the earlier workflow below validates only its explicitly identified tree.

The removal checks protect stable-ID retention and explicit evolution. They do not establish semantic truth, full historical source review, live model behavior, native Windows/macOS behavior, or deployment. The earlier migration and operational limits still apply.

## Policy 1.2.2 — prior GitHub Actions evidence

This prior report records observed checks on 10-16-2026, plus explicitly historical evidence. At its tested revision the canonical standing policy was version **1.2.2** with **159 standing rules** and **46 active verification rules**. Earlier Python results remain historical; see [the initial validation report](archive/INITIAL_VALIDATION.md).

## Exact GitHub Actions evidence

- **Tested PR:** [#14](https://github.com/Cucklord420/Toe-Tickling/pull/14), head `80f66b98e0f3193e49ce58951d8d417d49275e29`.
- **Successful workflow:** [Rule book audit run 38917082012](https://github.com/Cucklord420/Toe-Tickling/actions/runs/38917082012), on the pull-request merge commit `db1e54f342fe9987f6bef83c0640e131cb8ccda8`.
- **Merged main commit:** `ef959c387bcd4700bb9c2311adaed44823559c78`. The tested synthetic merge commit and the final squash-merged commit both have the **identical Git tree** `ead086107b4cd423ac8b7fea2c2d371c9cbf394f`; this is a verified content-identity comparison, not a claim that the commit IDs are identical.
- **Runner:** GitHub-hosted Ubuntu Linux x86_64; pinned Rust **1.99.1**, as upgraded in merged [PR #10](https://github.com/Cucklord420/Toe-Tickling/pull/10).

The successful workflow executed:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --locked --all-targets -- -D warnings
cargo test --workspace --locked
cargo run --locked -- check
cargo run --locked -p guidebook-audit -- check .
```

The CI logs show format and Clippy passed, with all **84 distinct Rust tests passing**: 11 independent-auditor unit tests, 24 adoption/integration tests, 26 security/CI tests, and 23 validation/policy/receipt tests. All had zero reported failures or ignored cases. The primary CLI reported 159 standing rules and 46 verification rules. The independent audit reported 14 modules and the same policy counts. These results prove the covered structural and executable checks for the tested tree, **not** actual compliance by AI models.

## Migration and operational limits

The Rust toolchain and Cargo.lock are pinned. The Rust application is the current maintenance/build/validation path. The original Python implementation's complete behavioral parity was **not** established by the latest workflow: the test suite covers selected functional requirements using synthetic fixtures, not a comprehensive side-by-side Python/Rust differential run on every original behavior.

Issue #23's focused CLI-root regression is documented in [the Python-to-Rust parity matrix](PYTHON_RUST_PARITY.md). It restores the original script-root selection for Rust `build`, `check`, and adoption commands by defaulting to `CARGO_MANIFEST_DIR`, while retaining `--root PATH` as an explicit override. Linux and Windows exact-head run [#42169337426](https://github.com/Cucklord420/Toe-Tickling/actions/runs/42169337426) passed at code commit `3ae0c8755c14d42d8c27f3232b51c657ebe35acd`; the canonical PR records checks on any later head. This does not establish byte-for-byte output parity or a complete differential run. The current Windows environment cannot run a fresh Cargo test because `link.exe` is unavailable, and no Python interpreter is installed for rerunning the historical reference suite.

There is no verified native Windows or macOS run, destructive hardware/storage run, true model-provider instruction-loading/compliance experiment, production deployment, account-global rule installation, or durable provider-memory write. No status or GitHub CI pass can prove a model read or applied instructions semantically. Local link/privacy pattern checks are limited safeguards, not guaranteed secret absence.

The original AGPL-3.0-only license remains intact. Generated SHA-256 digests identify exact content, not truth, permission, or origin authority. The source of each new compliance claim must remain the actual revision, dated observation, and corresponding logs.

## Older evidence

The 10-15-2026 policy 1.2.0 run with Rust 1.99.0 and 83 reported tests is superseded for current CI status, but preserved in repository history. Do not carry that test count forward to policy 1.2.2. Reverify this report when implementation, policy meaning, toolchain, or the checked tree changes.
