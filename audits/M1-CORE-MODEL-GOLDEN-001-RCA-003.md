# M1-CORE-MODEL-GOLDEN-001 — Root Cause Analysis #3

- Failure group: `M1-CORE-MODEL-GOLDEN-001`
- Milestone: M1
- Role producing this RCA: DEVELOPER
- Date: 2026-12-06 UTC
- Root attempts observed: 3
- Strategy switches recorded: 1
- Current repair target: the exact rustfmt diff emitted for code SHA `343e6517cb9c217fef838caff6ba99557bb04d2d`

## Failure evidence

| Attempt | Code SHA | Rust Fast CI run | Failed step | Observed root cause |
|---|---|---:|---|---|
| 1 | `21a559b5312d84a274f79019fc6ef627eff521b6` | `47660889452` | Format | Initial M1 source files were not formatted by the pinned CI rustfmt toolchain. |
| 2 | `17a828103384d92adc50b96adb7a4d13724704a9` | `47661074191` | Clippy/compile gate | Type mismatch in configurable request-body ceiling and invalid `&String` comparison in registered-ID validation. These were corrected in `2391ce05e58fe10d2ca78384ae29979ae2478d99` and `87daca80fd303472d4f109130d35de4a714dbc94`; exact-head run `47661349298` passed. |
| 3 | `343e6517cb9c217fef838caff6ba99557bb04d2d` | `47661467637` | Format | Newly added compatibility/security regressions tests and strict timestamp parsing did not follow canonical rustfmt line wrapping. CI reports only format diffs; Clippy, build, tests and license checks were not reached. |

## Root-cause analysis

The repeated failure pattern is not a Go-compatibility defect. The shared process defect is that source was manually formatted without executing the same rustfmt version used by CI. The local execution environment has no Rust toolchain, so a local `cargo fmt` claim would be false. The first formatting failure was fixed by editing from CI output, but later changes again used inferred formatting rather than treating the CI formatter as the canonical authority.

Attempt 2 was a separate compile-time issue: the configured byte ceiling was signed while the resolved limit is unsigned, and a string trim comparison used an invalid reference level. Both were addressed in the intervening commits and then proven by the exact-head successful run above. The third attempt is a regression of the formatting process, not a recurrence of those compiler errors.

## Mandatory strategy change

1. Stop hand-guessing formatter layout for changed Rust files.
2. Apply the exact formatting transformations reported by the CI rustfmt log for `343e6517cb9c217fef838caff6ba99557bb04d2d`, without altering the implementation or test semantics.
3. Commit the formatter-only repair on top of the current main head using an expected-SHA lease.
4. Require the full `Rust Fast CI` workflow on that exact repair SHA before changing the work item status or handing off to AUDITOR.
5. If another engineering CI failure occurs, increment the same root counter. Do not reset or split this failure group.

## Scope and safety

- The repair is restricted to M1-authorized `core-model` and `parity-cli` paths.
- No KEEP entry is removed, downgraded, or reclassified.
- No Go implementation or test code is copied.
- No lvguo-core source was consulted; M1 clean-room isolation remains intact.
- This RCA does not constitute an independent code audit or reviewer approval. AUDITOR and REVIEWER remain separate required roles.
