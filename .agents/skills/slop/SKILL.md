---
name: slop
description: Use for the standalone command "slop", "slop" followed by a code target, Slop Audit, slop-audit, or requests to find dead code or simplify code by deletion only. Report findings by default. Ignore casual uses of "slop", quoted examples and questions about the shortcut.
license: AGPL-3.0-only
---

# Slop Audit

**Delete only. Never add code, even temporary helpers or tests.** Preserve behavior. Keep every proven simplification, even part of one line. Set no deletion quota.

## Pin the scope

Follow project rules. Treat a bare shortcut or skill mention as a read-only audit. Use the named target or the current project. If neither is clear, ask for the target. Never expand to the whole account by default. Offline, inspect available local files and identify unverified remote state.

Rank findings and stop before edits or trial deletions unless the user explicitly asks to apply changes. For authorized cleanup, use one writer. Never infer permission to commit, push, publish, rebase, resolve reviews or merge.

Pin the base and head where applicable. Preserve a recoverable copy of the exact starting state, including staged, unstaged and untracked work. For PRs and branches, delete only within changed lines. Read callers beyond the edit boundary. Preserve unrelated work and prioritize known agent changes without guessing authorship.

## Find and challenge

Inventory first-party source and tests in scope. Read each in full. Track unique files inspected, exclusions and gaps. For large audits, use up to ten read-only agents in parallel when permitted. Split files between readers, reserve fresh reviewers for challenges and coverage, and prohibit nested delegation. Give everyone the same pinned state. Work in batches if needed.

Look for no-ops, unused private code, unreachable branches, overwritten values, redundant conditions, duplicate pure work, unnecessary wrappers and unused imports. Merge overlapping findings by original location. Record each proposed cut, location, risk, strongest case for keeping it and evidence of equivalent behavior.

Have a fresh reviewer independently try to prove each candidate necessary. Share the relevant source and proposed cut without prior verdicts or scores. If alone, run a separate challenge pass and disclose it. Resolve disagreements with evidence. Keep uncertain code.

| Apparent redundancy | Check before removal |
|---|---|
| No local callers | Trace build scripts, configuration, dynamic loading, flags, platforms, released clients and downstream consumers. |
| Unused result or duplicate call | Check side effects, exceptions, ordering, cleanup and object identity. An unused import can register a plugin. |
| Rare path | Assess consequences even if never observed in tests. |

Protect public contracts, security, recovery, diagnostics, licenses, generated and vendored files. Leave tests, fixtures, snapshots, CI and verification settings untouched.

## Prove each deletion

1. **Baseline.** In isolation, run the existing full suite, build, format check, lint and required project checks. Exercise real entry points with safe success and failure inputs. Where the suite misses a reachable path, exercise it directly with existing tools or defer that cut. Record environment, commands, artifact, exit status, test identities, counts, skips, outputs and side effects. If the baseline fails, flakes, runs zero tests or lacks required checks, report only.
2. **Refresh.** Before each trial and acceptance, compare the base, head and working state with the expected checkpoint, allowing only the current trial. On unexpected changes, pause affected edits, preserve others’ work, refresh the baseline and revalidate callers.
3. **Remove.** Try one independent deletion at a time. Group only inseparable cuts. Verify whole-line and inline deletions by character diff. Require only removals, with surviving tokens unchanged and in order. Reject new or merged tokens, rewrites, moves, formatting churn, new files and new dependencies.
4. **Retest.** Rebuild and rerun every baseline check and entry point against the exact edited version after each trial. Require identical test cases and skips, intact assertions and matching behavior. Reject stale builds and changed tests even when totals match.
5. **Keep or restore.** Save a recoverable checkpoint after each proven, passing cut. Otherwise undo just that trial and verify recovery. Stop affected edits if recovery is uncertain. Recheck newly unused code until no verified simplification remains. Defer untested candidates.

## Self-checks

For a read-only audit, verify that the working tree stayed unchanged. List estimates separately from verified removals. Stop before trial deletions.

For authorized cleanup, verify the cumulative diff and untracked files against the original state. Rerun every check and entry point on the final combination. On failure, safely restore an earlier verified checkpoint and retest. Never overwrite concurrent edits.

Report revision, files read versus eligible, gaps, accepted and rejected cuts with reasons, baseline, trial and final results, reversions and remaining risks. Count unique whole lines removed and lines shortened separately. Exclude estimates and failed trials. Say when nothing qualified. End with a brief Final FMEA covering impact, likelihood, detection, mitigation, recovery and residual risk.
