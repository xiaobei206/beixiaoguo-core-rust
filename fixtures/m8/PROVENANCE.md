# M8 global fixture audit contract

`fixture_manifest.json` inventories every regular file in fixtures/m1 through
fixtures/m7 at the verified M8 base, including per-milestone provenance files.
Its `git_blob_sha1` values are Git blob object IDs for exact-byte identity; they
are not signatures, provenance certificates or proof of legal rights. The M8
verifier recomputes the Git object ID from each file, compares the complete path
set, rejects symlinks and oversized files, checks provenance records, scans for
obvious secret markers/non-reserved URLs, and executes the existing M1–M7
semantic fixture verifiers.

New guest-cookie cases in `guest_cookie_cases.json` are invented input/expected
behaviour pairs for the M6 accepted follow-up; they contain no live cookies.
M8 itself and these new files are intentionally outside the m1–m7 manifest to
avoid self-reference.

This mechanism establishes reproducible fixture identity and basic static
guardrails only. It does not prove that every historical fixture was originally
authored independently, decide third-party rights, test live upstream behaviour,
or substitute for independent Auditor review. PM-FIXTURE-029 and the
AUD-M0-002 pre-public-release source-rights gate remain open until evidence is
independently accepted.
