# M2 Go V103 parity follow-up — 2026-12-06

- Repository: `xiaobei206/beixiaoguo-core-rust`
- Current main HEAD at handoff: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`
- Developer branch: `rotator/m2-go-parity-fixes-20261206`
- Developer branch HEAD: `261827bf45fe4e018c10a03d35f90d1c5f690f0e`
- PR: not returned by search (not confirmed)
- Role: DEVELOPER
- Milestone/work item: M2 / M2-PROTOCOL-DEVICE-SIGN-001

## Change scope
The candidate branch was produced from the current main and changes two production parity contracts:
1. Query component encoding: a space byte is emitted as `+` to match Go `url.QueryEscape` / `url.Values.Encode()`; a literal plus remains percent-encoded by the existing escape path.
2. V103 signing-family detection: the `/novel/commentapi/comment/list/` endpoint is recognized by the danmaku route predicate so POST maps to PlaybackV5.

## CI snapshot
```json
[
  {
    "id": 47681573377,
    "sha": "261827bf45fe4e018c10a03d35f90d1c5f690f0e",
    "event": "workflow_dispatch",
    "name": "Rust Fast CI",
    "status": "completed",
    "conclusion": "failure"
  },
  {
    "id": 47681559784,
    "sha": "261827bf45fe4e018c10a03d35f90d1c5f690f0e",
    "event": "push",
    "name": "Rust Fast CI",
    "status": "completed",
    "conclusion": "cancelled"
  },
  {
    "id": 47681559759,
    "sha": "261827bf45fe4e018c10a03d35f90d1c5f690f0e",
    "event": "push",
    "name": "Temporary Rotator M2 formatting bridge",
    "status": "completed",
    "conclusion": "success"
  }
]
```

## Required continuation
- Verify the branch and PR exact head SHA after the last push.
- Wait for Actions on that exact head; inspect all failed jobs/logs and fix automatically.
- Run workspace format, clippy, tests, and parity-cli verify-m1 / verify-m2.
- Do not update PARITY_ACCEPTANCE to PASS; DEVELOPER cannot self-audit.
- When all developer tests pass, hand over to AUDITOR and retain an immutable candidate SHA.

M0 rights gate `AUD-M0-002` remains a release blocker. MIT-only and all KEEP constraints remain in force.
