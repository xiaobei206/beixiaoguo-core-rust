# M2 DEVELOPER repair checkpoint — 2026-12-06

## Live refs
- Main/base SHA: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`.
- Candidate branch: `rotator/m2-go-compat-transport-20261206`.
- Candidate code/patch SHA: `7688b3ec8860a10ace7a3634bc88ebb70f3a27ed`.
- Prior candidate SHA: `26f3526cd7f9287f59b61e2e17c8a784c485e307`.
- Required workflow: Rust Fast CI, run `47684808453`, currently queued at the exact candidate head when this checkpoint was written.

## Repair scope
- `AUD-M2-001`: route classifier now decodes query keys and values using Go-compatible `+` and `%HH` semantics, without widening endpoint allowlists.
- `AUD-M2-002`: timestamp validation parses every query component, rejects malformed escapes/components and decoded duplicate `ts`/`_rticket`, and accepts the Legacy fields only in the terminal timestamp pair.
- `AUD-M2-003`: bracketed authorities must contain a parseable IPv6 literal; added valid IPv6, default-port and malformed bracketed-host regression cases.
- `fixtures/m2/signing_vectors.json` and `core-protocol::verify_m2` now cover encoded route keys/values and malformed/duplicate timestamp query vectors through the real checked-in fixture path.

## Governance / test gates
- Changed paths remain within the active M2 allowed paths and the fixture allowance.
- Exact previous candidate CI run `47683246903` is not substituted for the new SHA.
- Do not merge PR #2, mark M2 accepted, or write a PASS acceptance row until a fresh independent AUDITOR re-check and separate REVIEWER decision.
- Historical counters are append-only: root attempt 15, strategy switches 1, infrastructure failures 1. The new candidate has no known CI failure at checkpoint time.
- Next task: inspect run `47684808453` and its job steps. If completed/success on exact head, write its test evidence and transfer role to AUDITOR. If it fails, identify the first failing step and fix the defect.

Global source-rights finding `AUD-M0-002` remains open as a pre-Release gate.
