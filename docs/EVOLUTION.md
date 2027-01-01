# Keep the law alive

## 1.2.15 — 12-31-2026

The owner made proactive delegation a standing instruction. EXEC-009 requires assistants to seek useful parallel work on every request without a prompt, preserve quality, check shared usage before delegation and throughout the task, and cap the team at 128 subagents in total per task. Through 01-01-2027 in America/New_York, the stricter instruction requires all eligible work to be delegated with all available matching cloud helpers. S47 and S48 cover expiry, ongoing initiative, usage limits and one memory-intensive local job at a time. No access, capacity or spending authority changes. Verify actual runtime behavior separately.

## 1.2.14 — 12-29-2026

The owner narrowed when to show total cost of ownership. RES-007 applies separately to each option, including when a comparison mixes free and paid options. PLAY-002 and ENG-03 retain the full cost checks. S46 covers free use, a required subscription and an unknown fee. Refresh saved copies before testing adoption.

## 1.2.13 — 12-29-2026

The owner required GPU execution for all local model generation across projects. ENG-004 and ENG-04 cover production, tests, benchmarks and diagnostics while retaining CPU support work. S45 checks that missing or lost evidence stops generation without a CPU-only retry. Recheck each runtime after adoption. Existing quality, reasoning, context and safety requirements remain in force.

## 1.2.12 — 12-26-2026

The owner asked agents to check prior work on every request before starting over. AUTH-005 and AUTH-05 extend the continuity guidance from issue #34 to requests that appear new. S43 covers a reusable draft and a correction. S44 covers a “Continue” request after an upload times out. Current instructions and access limits still govern. Verify each runtime separately before claiming adoption.

## 1.2.11 — 12-25-2026

The owner asked for fixes that work across clients. ENG-004 and EXEC-05 now require a diagnosis at the layer that owns the behavior, an independent check of the shared path and evidence from each relevant configured client. S41 and S42 distinguish a shared defect from a client that sends malformed input. The rule preserves authorization, cost limits and a user's explicit request for a narrow change. Prior guidance remains in force. Check each runtime separately after updating its instructions.

## 1.2.10 — 12-25-2026

The owner requires a standing rule against hardcoding. ENG-021 applies to private and changeable data across projects. EXEC-03 and SAFE-06 require a trusted source, reproducible resolution and tests for changed and unavailable settings. S37 through S40 cover relocation, blank overrides, unsafe fallback, duplicated pins and missing secrets. A client may have a different environment after a restart. Verify the actual selection and rollback at the point of use. Existing trust, review and deployment controls remain in force. Adoption requires evidence from each runtime.

## 1.2.9 — 12-15-2026

The owner requested a standing default for useful parallel work. EXEC-009 now weighs time and independent review against coordination and usage costs. It requires matching model and reasoning settings by default, limits shared context and keeps verification with the lead. S36 covers lower and unknown settings and shared edit ownership. Existing approval and privacy boundaries remain in force. A guide update alone cannot establish adoption or equal outcomes across runtimes.

## 1.2.8 — 12-09-2026

Security and privacy take precedence over delivery. Strengthen SEC-004, SEC-007 and SEC-008; add SEC-009 and SEC-010 for runtime secret references, protected storage, password verification and exposure response. Scenario S35 exercises the distinction. No change to permission, review or deployment gates; no live adoption is asserted.

## 1.2.7 — 12-07-2026

Issue #34 records the owner's standing requirement for clear task labels, stable identity across fresh/resumed/cross-agent work, meaningful subtask checkpoints, deliberate corrections without duplicate tasks, privacy-safe public projections, and silent automation. EXEC-014 and S34 preserve those requirements without treating labels as authorization or proof of completion. The source and generated guide can be mechanically validated; actual runtime adoption across the acceptance paths remains unverified and must stay open until observed.

## 1.2.6 — 11-24-2026

Owner-directed EXEC-013 and AUD-021 require execution of explicitly authorized additions and proportionate FMEA before consequential action and at final delivery. Scenarios S32–S33 preserve security, review, evidence, silent-run and permission boundaries. No existing standing or scoped verification rule is removed. Local Rust execution is not available for this candidate; the existing required CI remains the integration gate. Runtime adoption is not established by document integrity.

## 1.2.5 — 10-30-2026

Issue #44 identified that repeated complaints can be mistaken for independent failures and that material unresolved reports can be obscured when no defensible denominator exists. RES-013 and scenarios S30–S31 preserve those distinctions without requiring every review site to be searched or allowing unsupported failure-rate estimates. The Rust validator preserves the new stable ID, while generated outputs and hashes remain derived from canonical sources. This is policy and mechanical integrity evidence, not proof of live agent adoption.

Nothing is static. Preserve durable intent while changing obsolete mechanisms. A review date is a prompt to investigate, not evidence that a rule is wrong or permission to weaken it.

## When to review

Recheck applicable guidance at every task intake. Review affected rules after a user correction, failed check, incident, tool/model/runtime change, changed API or license, source conflict, new technology, or newly discovered limitation. Review the complete register at least quarterly; initial calendar deadlines are 01-15-2027. The scheduled CI audit checks overdue metadata weekly. That schedule provides detection only; a human or authorized agent must do the semantic review.

Volatile release, stock, price, compatibility, deadline, and service-state claims need verification at the point of use even if the policy review date has not arrived. Keep those facts in dated project records rather than making them universal rules.

## Change protocol

1. Re-read current instructions and authorization. Capture the current policy commit and inspect concurrent work.
2. Identify the exact failed assumption or new requirement, source class, affected scope, and impacted rule IDs. Separate direct user statements from assistant suggestions, derived synthesis, and old context.
3. Propose the smallest coherent change with rationale, compatibility impact, risks, and verification. Do not silently replace a hard gate with a preference.
4. Edit `rules/` for the existing three-digit standing rules and `policy/rules.json` for the two-digit scoped verification register; both are binding. Keep `policy.json` source order and public-profile changes reviewable. Preserve IDs across wording improvements. For a typed-register replacement, retain the old rule with `status: superseded`, add the new active rule, and list the old ID in `supersedes`. For a Markdown standing rule, preserve its bullet declaration as an explicitly superseded historical obligation and point to its successor; do not silently delete the ID. Never reuse an ID for a different obligation. Record removed or narrowed requirements in the changelog.
5. Update operating procedures, scenarios, entry points, tests, provenance, and the changelog as needed. Build RULEBOOK.md, GUIDEBOOK.md, prompts, adapters, and digest lock with `cargo run --locked -- build`, deliberately refresh the reading manifest, and run checks and regression tests.
6. Review meaning and evidence independently of the renderer and checker. A passing test suite cannot authorize a policy change or prove the change matches the user's intent.
7. Recheck upstream movement before integration. Deliver an isolated commit/PR unless existing instructions authorize another path. Reconcile the other agent's work without deleting either side's valid requirements.
8. Invalidate prior adoption receipts for changed files. Re-present the changed guidance and rerun affected model behavior cases before claiming the new version is active.

## Conflicts and exceptions

Instruction priority is defined by AUTH-01. Within that boundary, current explicit user decisions govern their subjects. More-specific compatible project rules add constraints. A source's date, authority, scope, and evidence status all matter: a fresh assistant summary cannot overrule an older explicit user requirement by timestamp alone.

Record an unresolved conflict, stop the dependent action, and continue useful independent work. For an authorized exception, record who authorized it, exact rule IDs and task scope, rationale, expiration, compensating checks, and residual risk in the private record. Do not edit the global rule merely to make one task pass. Exceptions never justify invented test results.

## Concurrent-agent review

Compare the base revision, current remote branch heads, PR changes, and local dirty files. Unpublished work is unavailable evidence. Use isolated branches or worktrees where appropriate, preserve unrelated edits, and do not force-push. If both agents changed the same obligation, merge the intent and rerun the applicable scenarios. Avoid duplicate corpus reviewers or live writes. Final reporting must identify the revision actually inspected, not imply continuous observation.

## Open-ended scope

A finite rule book cannot enumerate every future failure. Treat uncovered risks as an audit finding: record the gap, adopt a safe scoped approach under current authorization, and add a regression case when useful. Do not promise perfect obedience, infallibility, perpetual monitoring, or automatic deployment merely because the guide exists.
