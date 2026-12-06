# M2 Reviewer #1 — handoff to DEVELOPER / PATCH — 2026-12-06

## Verified candidate and CI
- Live main/base SHA: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Candidate branch / PR #2 head: `rotator/m2-go-compat-transport-20261206` / `859536daa0c48899ba9319ff8a72d5cfac17d3ba`.
- PR #2 is open/draft/unmerged; base matches current main.
- Compare: 14 ahead / 0 behind; five changed files, all within the current M2 allowlist.
- Exact Rust Fast CI run 47688021135: completed/success; head SHA exactly equals candidate; required job 146203895267 and all required policy, Format, Clippy, Build, Test and dependency-license/advisory steps passed.
- Test totals from the job log: core-model 17, core-protocol 32, parity-cli unit 1, CLI integration 5. Synthetic fixtures and Fake Transport only; no live-upstream or physical-device claim.

## Reviewer decision
- The previous AUD-M2-001..009 repair set is supported by the exact candidate source/tests, the audit5 report, and exact-head CI.
- New open finding: **AUD-M2-010 P2**, URL path percent-escapes are not decoded before endpoint route matching.
- Evidence: pinned Go Core `v103_signer.go` parses with `url.Parse` then matches `u.Path`; Go URL.Path is decoded while RawPath/EscapedPath preserve encoded form. Rust `transport.rs::parse_absolute_url` stores the raw path substring; `signing.rs::classify_signing_family` matches it directly.
- Reproduction:
  `GET https://api.example.invalid/reading/bookapi/search/cue/v%31/?ts=1796292672&_rticket=1796292672345`
  Go decodes `v%31` to `v1` and selects Legacy; Rust currently returns no route family.
- Full finding and reviewer evidence: `reviews/M2-PROTOCOL-DEVICE-SIGN-001-2026-12-06-reviewer1.md`.

## Next task: DEVELOPER / PATCH
1. Use the same M2 work item and failure group; preserve all counters.
2. Correctly decode and validate URL path percent-escapes for Go-compatible endpoint-family matching and person/danmaku route shape checks. Preserve the original escaped path separately for transport/signature-target behavior; avoid double-decoding or broadening endpoint allowlists.
3. Add literal-vs-percent-escaped route regressions, malformed-path-escape rejection, and an M2 fixture consumed by `parity-cli verify-m2`.
4. Run `parity-cli verify-m1` and `verify-m2`; obtain exact-candidate Rust Fast CI, then hand back to an independent AUDITOR.
5. Keep the existing M2 allowlist and all KEEP rows. Do not read lvguo-core. Do not merge PR #2 until a fresh audit and reviewer decision.

## Gates and counters
- M2 remains unaccepted; no acceptance-row PASS, merge, tag, or Release.
- Global `AUD-M0-002` remains an open mandatory pre-Release source-rights gate.
- Preserve root_attempt_count=20, strategy_switch_count=1, infra_failure_count=1, same_root_failure_streak=0, last_deep_replan_at_root_attempt_count=0. No counter reset or artificial increment.

Next role: **DEVELOPER / PATCH**.
